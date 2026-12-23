//! Raw wgpu studio renderer. Host owns surface, device and pacing;
//! immutable model uploads are reused for camera changes.
use formwright_engine::Character;
use formwright_geometry::Scene;
mod gpu;
pub use gpu::{Frame, Renderer, Uploaded};

/// Session-only lighting choices; no changes to character or mesh buffers.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StudioLight {
    #[default]
    Studio,
    Soft,
    Raking,
}
impl StudioLight {
    pub const ALL: [Self; 3] = [Self::Studio, Self::Soft, Self::Raking];

    pub const fn next(self) -> Self {
        match self {
            Self::Studio => Self::Soft,
            Self::Soft => Self::Raking,
            Self::Raking => Self::Studio,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub target_y: f32,
    pub target_x: f32,
    pub target_z: f32,
    pub orthographic: bool,
    pub light: StudioLight,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            yaw: 0.,
            pitch: 0.,
            distance: 3.4,
            target_y: 0.90,
            target_x: 0.,
            target_z: 0.,
            orthographic: false,
            light: StudioLight::Studio,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inspection {
    Body,
    Face,
    LeftHand,
    RightHand,
    LeftFoot,
    RightFoot,
    LowerBody,
}
impl Inspection {
    pub fn target(self, character: &Character) -> [f32; 3] {
        match self {
            Self::Body => [0., 0.90, 0.],
            Self::Face => [0., formwright_geometry::face_view_target(character), 0.],
            Self::LeftHand => formwright_geometry::hand_view_target(character, true),
            Self::RightHand => formwright_geometry::hand_view_target(character, false),
            Self::LeftFoot => formwright_geometry::foot_view_target(character, true),
            Self::RightFoot => formwright_geometry::foot_view_target(character, false),
            Self::LowerBody => formwright_geometry::lower_body_view_target(character),
        }
    }
    pub fn distance(self) -> f32 {
        match self {
            Self::Body => 3.4,
            Self::Face => 0.95,
            Self::LowerBody => 1.9,
            Self::LeftHand | Self::RightHand | Self::LeftFoot | Self::RightFoot => 0.60,
        }
    }
}
impl Camera {
    pub fn aim(self, view: Inspection, character: &Character) -> Self {
        let [target_x, target_y, target_z] = view.target(character);
        Self {
            target_x,
            target_y,
            target_z,
            ..self
        }
    }
    pub fn uniform(self, width: u32, height: u32) -> Option<[f32; 12]> {
        if width == 0
            || height == 0
            || ![
                self.yaw,
                self.pitch,
                self.distance,
                self.target_y,
                self.target_x,
                self.target_z,
            ]
            .iter()
            .all(|x| x.is_finite())
        {
            return None;
        }
        // Exact cardinal bases match the native mobile camera packets.
        // An adjacent free-orbit angle must still use its actual rotation.
        use std::f32::consts::{FRAC_PI_2, PI};
        const THREE_QUARTERS: f32 = 3. * FRAC_PI_2;
        const NEG_HALF_PI: f32 = -FRAC_PI_2;
        const NEG_PI: f32 = -PI;
        const NEG_THREE_QUARTERS: f32 = -THREE_QUARTERS;
        let (s, c) = match self.yaw {
            0. => (0., 1.),
            FRAC_PI_2 | NEG_THREE_QUARTERS => (1., 0.),
            PI | NEG_PI => (0., -1.),
            THREE_QUARTERS | NEG_HALF_PI => (-1., 0.),
            yaw => yaw.sin_cos(),
        };
        let (sp, cp) = self.pitch.clamp(-1.45, 1.45).sin_cos();
        Some([
            s,
            c,
            sp,
            cp,
            self.distance.clamp(0.18, 8.0),
            self.target_y.clamp(-0.2, 2.2),
            width as f32 / height as f32,
            2.4142137,
            self.target_x.clamp(-2.2, 2.2),
            self.target_z.clamp(-2.2, 2.2),
            f32::from(u8::from(self.orthographic)),
            f32::from(self.light as u8),
        ])
    }
}
#[derive(Debug)]
pub struct Prepared {
    pub vertices: Vec<u8>,
    pub indices: Vec<u8>,
    pub index_count: u32,
}
/// Pack bounded, material-colored vertices and indices into one draw.
pub fn prepare(scene: &Scene) -> Option<Prepared> {
    let mut vertex_count = 0usize;
    let mut index_count = 0usize;
    for part in &scene.parts {
        vertex_count = vertex_count.checked_add(part.mesh.positions.len())?;
        index_count = index_count.checked_add(part.mesh.indices.len())?;
    }
    if vertex_count == 0 || index_count == 0 || vertex_count > 1_000_000 || index_count > 6_000_000
    {
        return None;
    }
    let mut vertices = Vec::with_capacity(vertex_count * 32);
    let mut indices = Vec::with_capacity(index_count * 4);
    let mut base = 0u32;
    for part in &scene.parts {
        let mesh = &part.mesh;
        // Refuse a material primitive that cannot contribute a draw.
        if mesh.positions.is_empty() || mesh.indices.is_empty() {
            return None;
        }
        if mesh.positions.len() != mesh.normals.len()
            || mesh.positions.len() != mesh.uvs.len()
            || part
                .tints
                .as_ref()
                .is_some_and(|t| t.len() != mesh.positions.len())
            || mesh.uvs.iter().flatten().any(|v| !v.is_finite())
            || !mesh.indices.len().is_multiple_of(3)
            || !part
                .material
                .color
                .iter()
                .all(|x| x.is_finite() && (0.0..=1.0).contains(x))
            || !(0.0..=1.0).contains(&part.material.roughness)
        {
            return None;
        }
        for (i, (p, n)) in mesh.positions.iter().zip(&mesh.normals).enumerate() {
            for x in p.iter().chain(n) {
                if !x.is_finite() {
                    return None;
                }
                vertices.extend(x.to_le_bytes());
            }
            for value in part.preview_material(i) {
                vertices.extend(value.to_le_bytes());
            }
        }
        for &index in &mesh.indices {
            if index as usize >= mesh.positions.len() {
                return None;
            }
            indices.extend((base + index).to_le_bytes());
        }
        base += mesh.positions.len() as u32;
    }
    Some(Prepared {
        vertices,
        indices,
        index_count: index_count as u32,
    })
}
