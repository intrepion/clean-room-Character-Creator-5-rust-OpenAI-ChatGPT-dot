//! Native viewport with raw-wgpu character editor overlay.
use formwright_desktop::{
    Action, Session, ViewAngle,
    panel::{self, Command as PanelCommand, Layout},
};
use formwright_engine::{
    Appearance, ExpressionPreset, FacePreset, Joint, Morph, PosePreset, ProportionPreset,
};
use formwright_geometry::character_scene;
use formwright_render::{Frame, Renderer, Uploaded, prepare};
use std::{path::PathBuf, sync::Arc};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalPosition},
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

struct PanelView<'a> {
    size: [u32; 2],
    session: &'a Session,
    selected: Morph,
    pose_page: usize,
    fine: bool,
    shape_group: panel::ShapeGroup,
    status: &'a str,
}
#[derive(PartialEq, Eq)]
struct PanelKey {
    size: [u32; 2],
    character: formwright_engine::Character,
    comparing: bool,
    inspection: formwright_render::Inspection,
    angle: Option<ViewAngle>,
    orthographic: bool,
    selected: Morph,
    pose_page: usize,
    fine: bool,
    shape_group: panel::ShapeGroup,
    dirty: bool,
    status: String,
}
struct PanelGpu {
    pipeline: wgpu::RenderPipeline,
    buffer: wgpu::Buffer,
    vertices: Vec<f32>,
    bytes: Vec<u8>,
    key: Option<PanelKey>,
    count: u32,
}
impl PanelGpu {
    const MAX_FLOATS: usize = 160_000;
    fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Original editor overlay"),
            source: wgpu::ShaderSource::Wgsl(
                r#"
struct Out { @builtin(position) clip: vec4<f32>, @location(0) color: vec3<f32> };
@vertex fn vs(@location(0) pos: vec2<f32>, @location(1) color: vec3<f32>) -> Out {
    return Out(vec4<f32>(pos,0.,1.),color);
}
@fragment fn fs(v: Out) -> @location(0) vec4<f32> { return vec4<f32>(v.color,1.); }
"#
                .into(),
            ),
        });
        let attributes = wgpu::vertex_attr_array![0=>Float32x2,1=>Float32x3];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Formwright panel"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 20,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &attributes,
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Reusable overlay vertices"),
            size: (Self::MAX_FLOATS * 4) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            pipeline,
            buffer,
            vertices: Vec::new(),
            bytes: Vec::new(),
            key: None,
            count: 0,
        }
    }
    fn draw(
        &mut self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        view: PanelView<'_>,
    ) -> Result<(), String> {
        let dirty = view.session.dirty();
        if !self.key.as_ref().is_some_and(|k| {
            k.size == view.size
                && &k.character == view.session.character()
                && k.selected == view.selected
                && k.pose_page == view.pose_page
                && k.fine == view.fine
                && k.shape_group == view.shape_group
                && k.dirty == dirty
                && k.comparing == view.session.is_comparing()
                && k.inspection == view.session.inspection()
                && k.angle == view.session.view_angle()
                && k.orthographic == view.session.orthographic()
                && k.status == view.status
        }) {
            let layout = Layout::new(view.size)
                .ok_or("Invalid panel size")?
                .with_pose_page(view.pose_page)
                .with_fine(view.fine)
                .with_shape_group(view.shape_group);
            panel::build(
                layout,
                view.session,
                view.selected,
                view.status,
                &mut self.vertices,
            );
            if self.vertices.len() > Self::MAX_FLOATS {
                return Err("Editor panel exceeds vertex budget".into());
            }
            self.bytes.clear();
            for &x in &self.vertices {
                self.bytes.extend_from_slice(&x.to_le_bytes());
            }
            self.count = (self.vertices.len() / 5) as u32;
            queue.write_buffer(&self.buffer, 0, &self.bytes);
            self.key = Some(PanelKey {
                size: view.size,
                character: view.session.character().clone(),
                selected: view.selected,
                pose_page: view.pose_page,
                fine: view.fine,
                shape_group: view.shape_group,
                dirty,
                comparing: view.session.is_comparing(),
                inspection: view.session.inspection(),
                angle: view.session.view_angle(),
                orthographic: view.session.orthographic(),
                status: view.status.into(),
            });
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Opaque editor overlay"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.buffer.slice(..));
        pass.draw(0..self.count, 0..1);
        Ok(())
    }
}

struct Gpu {
    instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    panel: PanelGpu,
    mesh: Uploaded,
    drawable: bool,
}
impl Gpu {
    fn new(
        window: Arc<Window>,
        event_loop: &ActiveEventLoop,
        session: &Session,
    ) -> Result<Self, String> {
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(
                Box::new(event_loop.owned_display_handle()),
            ));
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| e.to_string())?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        eprintln!("Formwright adapter: {:?}", adapter.get_info());
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_limits: wgpu::Limits::downlevel_defaults(),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let size = window.inner_size();
        let config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("No compatible surface configuration")?;
        let renderer = Renderer::new(&device, config.format);
        let panel = PanelGpu::new(&device, config.format);
        let mesh = Self::upload(&device, session)?;
        let mut gpu = Self {
            instance,
            surface,
            device,
            queue,
            config,
            renderer,
            panel,
            mesh,
            drawable: false,
        };
        gpu.resize(size.width, size.height);
        Ok(gpu)
    }
    fn upload(device: &wgpu::Device, session: &Session) -> Result<Uploaded, String> {
        let scene = character_scene(session.display_character()).ok_or("Invalid scene")?;
        let prepared = prepare(&scene).ok_or("Invalid render mesh")?;
        Ok(Uploaded::new(device, &prepared))
    }
    fn resize(&mut self, width: u32, height: u32) {
        let max = self.device.limits().max_texture_dimension_2d;
        self.drawable = width > 0 && height > 0 && width <= max && height <= max;
        if self.drawable {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
        }
    }
    fn draw(&mut self, window: &Arc<Window>, view: PanelView<'_>) -> Result<(), String> {
        if !self.drawable {
            return Ok(());
        }
        use wgpu::CurrentSurfaceTexture::*;
        let (texture, suboptimal) = match self.surface.get_current_texture() {
            Success(texture) => (texture, false),
            Suboptimal(texture) => (texture, true),
            Timeout | Occluded => return Ok(()),
            Outdated => {
                self.surface.configure(&self.device, &self.config);
                window.request_redraw();
                return Ok(());
            }
            Lost => {
                self.surface = self
                    .instance
                    .create_surface(window.clone())
                    .map_err(|e| e.to_string())?;
                self.surface.configure(&self.device, &self.config);
                window.request_redraw();
                return Ok(());
            }
            Validation => return Err("Surface validation failed".into()),
        };
        let target = texture.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let panel =
            Layout::new([self.config.width, self.config.height]).ok_or("Invalid panel size")?;
        if !self.renderer.render_viewport(
            Frame {
                device: &self.device,
                queue: &self.queue,
                encoder: &mut encoder,
                target: &target,
                size: [self.config.width, self.config.height],
                camera: view.session.camera(),
            },
            &self.mesh,
            panel.viewport_width(),
        ) {
            return Err("Invalid viewport dimensions".into());
        }
        self.panel.draw(&self.queue, &mut encoder, &target, view)?;
        self.queue.submit([encoder.finish()]);
        window.pre_present_notify();
        self.queue.present(texture);
        if suboptimal {
            self.surface.configure(&self.device, &self.config);
        }
        Ok(())
    }
}
struct App {
    window: Option<Arc<Window>>,
    gpu: Option<Gpu>,
    session: Session,
    project: PathBuf,
    export: PathBuf,
    selected: usize,
    pose_page: usize,
    fine: bool,
    shape_group: panel::ShapeGroup,
    dragging: bool,
    cursor: Option<PhysicalPosition<f64>>,
    status: String,
    failed: bool,
    discard_armed: bool,
}
impl App {
    fn title(&self) {
        if let Some(w) = &self.window {
            let m = Morph::ALL[self.selected];
            w.set_title(&format!("Formwright • {}{:?}: {} • Tab select | G group | F precision | +/- shape | 1/2/3/4 skin/eyes/outfit/hair | drag/scroll orbit | Z/Y undo/redo | F4 recovery copy | F5 save | F6 GLB | F12 reload • {}",
                if self.session.is_comparing() && self.session.dirty() { "REFERENCE VIEW * " } else if self.session.is_comparing() { "REFERENCE VIEW " } else if self.session.dirty() { "* " } else { "" }, m, self.session.character().morph(m), self.status));
            w.request_redraw();
        }
    }
    fn action(&mut self, action: Action) {
        let change = self.session.apply(action);
        if change.geometry {
            self.discard_armed = false;
            if let Some(gpu) = &mut self.gpu {
                match Gpu::upload(&gpu.device, &self.session) {
                    Ok(mesh) => gpu.mesh = mesh,
                    Err(error) => {
                        self.status = error;
                        self.title();
                        return;
                    }
                }
            }
            self.status.clear();
            self.title();
        }
        if matches!(action, Action::MarkReference) && change.redraw {
            self.status = "Reference set".into();
            self.title();
        }
        if change.redraw
            && let Some(w) = &self.window
        {
            w.request_redraw();
        }
    }
    fn close(&mut self, event_loop: &ActiveEventLoop) {
        if self.session.dirty() {
            self.discard_armed = true;
            self.status = "Unsaved changes: F5 to save, F10 to explicitly discard and close".into();
            self.title();
        } else {
            event_loop.exit();
        }
    }
    fn cycle_shape_group(&mut self) {
        self.shape_group = self.shape_group.next();
        if !self.shape_group.includes(Morph::ALL[self.selected]) {
            self.selected = Morph::ALL
                .iter()
                .position(|&m| m == self.shape_group.first())
                .expect("known shape");
        }
        self.title();
    }
    fn panel_command(&mut self, command: PanelCommand, ev: &ActiveEventLoop) {
        match command {
            PanelCommand::Select(m) => {
                self.selected = Morph::ALL
                    .iter()
                    .position(|&item| item == m)
                    .expect("known shape");
                self.title();
            }
            PanelCommand::Adjust(m, n) => {
                self.selected = Morph::ALL
                    .iter()
                    .position(|&item| item == m)
                    .expect("known shape");
                self.action(Action::Adjust(m, n));
                self.title();
            }
            PanelCommand::ResetSelected => {
                self.action(Action::ResetMorph(Morph::ALL[self.selected]))
            }
            PanelCommand::ToggleShapeGroup => self.cycle_shape_group(),
            PanelCommand::ToggleFine => {
                self.fine = !self.fine;
                self.title();
            }
            PanelCommand::MirrorPose => self.action(Action::MirrorPose),
            PanelCommand::ResetPose => self.action(Action::ResetPose),
            PanelCommand::TogglePosePage => {
                self.pose_page = (self.pose_page + 1) % panel::POSE_PAGE_COUNT;
                self.title();
            }
            PanelCommand::PreviousPosePage => {
                self.pose_page = panel::previous_pose_page(self.pose_page);
                self.title();
            }
            PanelCommand::ResetJoint(j) => {
                self.action(Action::AdjustJoint(j, -self.session.character().joint(j)))
            }
            PanelCommand::AdjustJoint(j, n) => self.action(Action::AdjustJoint(j, n)),
            PanelCommand::Cycle(a) => self.action(Action::Cycle(a)),
            PanelCommand::Preset(preset) => self.action(Action::Preset(preset)),
            PanelCommand::BodyPreset(preset) => self.action(Action::BodyPreset(preset)),
            PanelCommand::FacePreset(preset) => self.action(Action::FacePreset(preset)),
            PanelCommand::PosePreset(preset) => self.action(Action::PosePreset(preset)),
            PanelCommand::ExpressionPreset(preset) => self.action(Action::ExpressionPreset(preset)),
            PanelCommand::MarkReference => self.action(Action::MarkReference),
            PanelCommand::ToggleComparison => self.action(Action::ToggleComparison),
            PanelCommand::Undo => self.action(Action::Undo),
            PanelCommand::Redo => self.action(Action::Redo),
            PanelCommand::Save => self.key(&Key::Named(NamedKey::F5), ev),
            PanelCommand::Export => self.key(&Key::Named(NamedKey::F6), ev),
            PanelCommand::RecoveryCopy => self.key(&Key::Named(NamedKey::F4), ev),
            PanelCommand::Reload => self.key(&Key::Named(NamedKey::F12), ev),
            PanelCommand::ExportRigged => self.key(&Key::Named(NamedKey::F7), ev),
            PanelCommand::ExportExpression => self.key(&Key::Named(NamedKey::F11), ev),
            PanelCommand::ExportCage => self.export_cage(),
            PanelCommand::FrameFace(face) => self.action(Action::FrameFace(face)),
            PanelCommand::FrameHand(left) => self.action(Action::FrameHand(left)),
            PanelCommand::FrameFoot(left) => self.action(Action::FrameFoot(left)),
            PanelCommand::FrameLowerBody => self.action(Action::FrameLowerBody),
            PanelCommand::ToggleProjection => self.action(Action::ToggleProjection),
            PanelCommand::CycleAngle => self.action(Action::CycleAngle),
            PanelCommand::CycleLight => self.action(Action::CycleLight),
            PanelCommand::Zoom(n) => self.action(Action::Zoom(n as f32 * 0.25)),
        }
    }
    fn export_cage(&mut self) {
        let field = Morph::ALL[self.selected];
        let path = self.export.with_extension(format!("{field:?}.cage.glb"));
        self.status = self
            .session
            .export_cage_morph(&path, field)
            .map(|()| format!("Rest cage exported: {field:?}"))
            .unwrap_or_else(|e| format!("Cage export failed: {e}"));
        self.title();
    }
    fn key(&mut self, code: &Key, ev: &ActiveEventLoop) {
        let action = match code {
            Key::Named(NamedKey::ArrowLeft) => Action::Orbit(-0.15, 0.),
            Key::Named(NamedKey::ArrowRight) => Action::Orbit(0.15, 0.),
            Key::Named(NamedKey::ArrowUp) => Action::Orbit(0., 0.1),
            Key::Named(NamedKey::ArrowDown) => Action::Orbit(0., -0.1),
            Key::Named(NamedKey::F8) => Action::MarkReference,
            Key::Named(NamedKey::F9) => Action::ToggleComparison,
            Key::Named(NamedKey::Home) => Action::ResetMorph(Morph::ALL[self.selected]),
            Key::Named(NamedKey::PageUp) => Action::Zoom(-0.25),
            Key::Named(NamedKey::PageDown) => Action::Zoom(0.25),
            Key::Character(c) if matches!(c.as_str(), "=" | "+") => {
                Action::Adjust(Morph::ALL[self.selected], if self.fine { 1 } else { 100 })
            }
            Key::Character(c) if c == "-" => {
                Action::Adjust(Morph::ALL[self.selected], if self.fine { -1 } else { -100 })
            }
            Key::Character(c) if c.eq_ignore_ascii_case("1") => Action::Cycle(Appearance::Skin),
            Key::Character(c) if c.eq_ignore_ascii_case("2") => Action::Cycle(Appearance::Eyes),
            Key::Character(c) if c.eq_ignore_ascii_case("3") => Action::Cycle(Appearance::Outfit),
            Key::Character(c) if c.eq_ignore_ascii_case("4") => Action::Cycle(Appearance::Hair),
            Key::Character(c) if c.eq_ignore_ascii_case("c") => {
                Action::Cycle(Appearance::HairColor)
            }
            Key::Character(c) if matches!(c.as_str(), "5" | "6" | "7" | "8" | "9") => {
                if self.pose_page == panel::POSE_PRESET_PAGE {
                    if let Some(&preset) =
                        PosePreset::ALL.get(c.parse::<usize>().expect("pose key") - 5)
                    {
                        self.action(Action::PosePreset(preset));
                    }
                    return;
                }
                let Some(&j) = Joint::ALL[panel::pose_range(self.pose_page)]
                    .get(c.parse::<usize>().expect("pose key") - 5)
                else {
                    return;
                };
                let value = self.session.character().joint(j);
                Action::AdjustJoint(
                    j,
                    if value >= j.range().1 {
                        -value
                    } else if self.fine {
                        1
                    } else {
                        150
                    },
                )
            }
            Key::Character(c)
                if self.shape_group == panel::ShapeGroup::Body
                    && matches!(c.to_ascii_lowercase().as_str(), "q" | "w" | "e" | "r") =>
            {
                Action::BodyPreset(match c.to_ascii_lowercase().as_str() {
                    "q" => ProportionPreset::Balanced,
                    "w" => ProportionPreset::Longline,
                    "e" => ProportionPreset::Broad,
                    _ => ProportionPreset::Compact,
                })
            }
            Key::Character(c)
                if self.shape_group == panel::ShapeGroup::Face
                    && matches!(c.to_ascii_lowercase().as_str(), "q" | "w" | "e" | "r") =>
            {
                Action::FacePreset(match c.to_ascii_lowercase().as_str() {
                    "q" => FacePreset::Neutral,
                    "w" => FacePreset::Soft,
                    "e" => FacePreset::Angular,
                    _ => FacePreset::Narrow,
                })
            }
            Key::Character(c) if c.eq_ignore_ascii_case("g") => {
                self.cycle_shape_group();
                return;
            }
            Key::Character(c) if c.eq_ignore_ascii_case("f") => {
                self.fine = !self.fine;
                self.title();
                return;
            }
            Key::Character(c) if c == "[" => {
                self.pose_page = panel::previous_pose_page(self.pose_page);
                self.title();
                return;
            }
            Key::Character(c) if c.eq_ignore_ascii_case("p") || c == "]" => {
                self.pose_page = (self.pose_page + 1) % panel::POSE_PAGE_COUNT;
                self.title();
                return;
            }
            Key::Character(c) if c.eq_ignore_ascii_case("h") => Action::FrameFace(true),
            Key::Character(c) if c.eq_ignore_ascii_case("b") => Action::FrameFace(false),
            Key::Character(c) if c.eq_ignore_ascii_case("j") => Action::FrameHand(true),
            Key::Character(c) if c.eq_ignore_ascii_case("k") => Action::FrameHand(false),
            Key::Character(c) if c.eq_ignore_ascii_case("u") => Action::FrameFoot(true),
            Key::Character(c) if c.eq_ignore_ascii_case("i") => Action::FrameFoot(false),
            Key::Character(c) if c.eq_ignore_ascii_case("o") => Action::ToggleProjection,
            Key::Character(c) if c.eq_ignore_ascii_case("d") => Action::FrameLowerBody,
            Key::Character(c) if c.eq_ignore_ascii_case("v") => Action::CycleAngle,
            Key::Character(c) if c.eq_ignore_ascii_case("s") => Action::CycleLight,
            Key::Character(c) if c.eq_ignore_ascii_case("t") => Action::Cycle(Appearance::TopColor),
            Key::Character(c) if c.eq_ignore_ascii_case("l") => {
                Action::Cycle(Appearance::BottomColor)
            }
            Key::Character(c) if c.eq_ignore_ascii_case("m") => Action::MirrorPose,
            Key::Character(c) if c.eq_ignore_ascii_case("n") => Action::ResetPose,
            Key::Character(c) if c.eq_ignore_ascii_case("z") => Action::Undo,
            Key::Character(c) if c.eq_ignore_ascii_case("y") => Action::Redo,
            Key::Named(NamedKey::Tab) => {
                let next = self.shape_group.next_morph(Morph::ALL[self.selected]);
                self.selected = Morph::ALL
                    .iter()
                    .position(|&m| m == next)
                    .expect("known shape");
                self.title();
                return;
            }
            Key::Named(NamedKey::F3) => {
                Action::ExpressionPreset(ExpressionPreset::next_for(self.session.character()))
            }
            Key::Named(NamedKey::F2) => {
                let [s, h, a, l] = self.session.rig_dimensions();
                self.status = format!("RIG MM S{s} H{h} A{a} L{l}");
                self.title();
                return;
            }
            Key::Named(NamedKey::F4) => {
                self.discard_armed = false;
                self.status = match self.session.save_recovery_copy(&self.project) {
                    Ok(path) => format!("Recovery saved: {}", path.display()),
                    Err(error) => format!("Recovery failed: {error}"),
                };
                self.title();
                return;
            }
            Key::Named(NamedKey::F5) => {
                self.discard_armed = false;
                self.status = self
                    .session
                    .save(&self.project)
                    .map(|()| "Saved".into())
                    .unwrap_or_else(|e| format!("Save failed: {e}"));
                self.title();
                return;
            }
            Key::Named(NamedKey::F12) => {
                self.discard_armed = false;
                self.status = match self.session.prepare_reload(&self.project) {
                    Ok(Some(candidate)) => {
                        if let Some(gpu) = &mut self.gpu {
                            match Gpu::upload(&gpu.device, &candidate) {
                                Ok(mesh) => {
                                    gpu.mesh = mesh;
                                    self.session = candidate;
                                    "Reloaded saved project".into()
                                }
                                Err(error) => format!("Reload failed: {error}"),
                            }
                        } else {
                            "Reload unavailable".into()
                        }
                    }
                    Ok(None) => "Unsaved changes: save or undo before reloading".into(),
                    Err(error) => format!("Reload failed: {error}"),
                };
                self.title();
                return;
            }
            Key::Named(NamedKey::F6) => {
                self.status = self
                    .session
                    .export(&self.export)
                    .map(|()| "GLB exported".into())
                    .unwrap_or_else(|e| format!("Export failed: {e}"));
                self.title();
                return;
            }
            Key::Named(NamedKey::F7) => {
                let path = self.export.with_extension("rigged.glb");
                self.status = self
                    .session
                    .export_rigged(&path)
                    .map(|()| "Rigged GLB exported".into())
                    .unwrap_or_else(|e| format!("Rigged export failed: {e}"));
                self.title();
                return;
            }
            Key::Character(c) if c.eq_ignore_ascii_case("x") => {
                self.export_cage();
                return;
            }
            Key::Named(NamedKey::F11) => {
                let path = self.export.with_extension("expression.glb");
                self.status = self
                    .session
                    .export_expression(&path)
                    .map(|()| "Expression GLB exported".into())
                    .unwrap_or_else(|e| format!("Expression export failed: {e}"));
                self.title();
                return;
            }
            Key::Named(NamedKey::Escape) => {
                self.close(ev);
                return;
            }
            Key::Named(NamedKey::F10) => {
                if self.discard_armed {
                    ev.exit();
                } else {
                    self.close(ev);
                }
                return;
            }
            _ => return,
        };
        self.action(action);
    }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, ev: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let result = ev
            .create_window(
                Window::default_attributes()
                    .with_title("Formwright")
                    .with_inner_size(LogicalSize::new(960., 720.)),
            )
            .map_err(|e| e.to_string())
            .and_then(|window| {
                let window = Arc::new(window);
                let gpu = Gpu::new(window.clone(), ev, &self.session)?;
                self.gpu = Some(gpu);
                self.window = Some(window.clone());
                self.title();
                window.request_redraw();
                Ok(())
            });
        if let Err(error) = result {
            eprintln!("Formwright startup: {error}");
            self.failed = true;
            ev.exit();
        }
    }
    fn window_event(&mut self, ev: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(window) = self.window.clone().filter(|w| w.id() == id) else {
            return;
        };
        match event {
            WindowEvent::CloseRequested => self.close(ev),
            WindowEvent::Resized(size) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(size.width, size.height);
                }
                window.request_redraw();
            }
            WindowEvent::Occluded(false) => window.request_redraw(),
            WindowEvent::Focused(false) | WindowEvent::CursorLeft { .. } => {
                self.dragging = false;
                self.cursor = None;
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                self.dragging = false;
                if state == ElementState::Pressed {
                    let size = window.inner_size();
                    if let (Some(position), Some(layout)) =
                        (self.cursor, Layout::new([size.width, size.height]))
                    {
                        let point = [position.x as f32, position.y as f32];
                        if let Some(command) = layout
                            .with_pose_page(self.pose_page)
                            .with_fine(self.fine)
                            .with_shape_group(self.shape_group)
                            .command(point)
                        {
                            self.panel_command(command, ev);
                        } else if !panel::contains(point, layout) {
                            self.dragging = true;
                        }
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let previous = self.cursor.replace(position);
                if self.dragging
                    && let Some(previous) = previous
                {
                    self.action(Action::Orbit(
                        (position.x - previous.x) as f32 * 0.006,
                        (position.y - previous.y) as f32 * 0.006,
                    ));
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let y = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.,
                };
                self.action(Action::Zoom(-y * 0.15));
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed && !event.repeat =>
            {
                self.key(&event.logical_key, ev);
            }
            WindowEvent::RedrawRequested => {
                if let Some(gpu) = &mut self.gpu
                    && let Err(error) = gpu.draw(
                        &window,
                        PanelView {
                            size: [gpu.config.width, gpu.config.height],
                            session: &self.session,
                            selected: Morph::ALL[self.selected],
                            pose_page: self.pose_page,
                            fine: self.fine,
                            shape_group: self.shape_group,
                            status: &self.status,
                        },
                    )
                    && self.status != error
                {
                    self.status = error;
                    self.title();
                }
            }
            _ => {}
        }
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let project = PathBuf::from(args.next().ok_or(
        "Usage: formwright-desktop PROJECT.formwright OUTPUT.glb [--pose-from SOURCE.formwright | --shape-from SOURCE.formwright body|face | --expression-from SOURCE.formwright]",
    )?);
    let export = PathBuf::from(
        args.next()
            .ok_or("An explicit GLB export path is required")?,
    );
    use formwright_engine::ShapeRegion;
    enum Transfer {
        Pose(PathBuf),
        Expression(PathBuf),
        Shape(PathBuf, ShapeRegion),
    }
    let transfer = match args.next() {
        None => None,
        Some(flag) if flag == "--pose-from" => Some(Transfer::Pose(PathBuf::from(
            args.next().ok_or("--pose-from requires a source project")?,
        ))),
        Some(flag) if flag == "--expression-from" => Some(Transfer::Expression(PathBuf::from(
            args.next().ok_or("--expression-from requires a source project")?,
        ))),
        Some(flag) if flag == "--shape-from" => {
            let source = PathBuf::from(args.next().ok_or("--shape-from requires a source project")?);
            let region = match args.next().as_deref().and_then(std::ffi::OsStr::to_str) {
                Some("body") => ShapeRegion::Body,
                Some("face") => ShapeRegion::Face,
                _ => return Err("--shape-from region must be body or face".into()),
            };
            Some(Transfer::Shape(source, region))
        }
        Some(_) => return Err("Expected optional --pose-from SOURCE.formwright or --shape-from SOURCE.formwright body|face or --expression-from SOURCE.formwright".into()),
    };
    if args.next().is_some() || project == export {
        return Err(
            "Provide distinct project and GLB paths, and one optional component source".into(),
        );
    }
    let mut session = Session::new();
    match session.reload(&project) {
        Ok(()) => {}
        Err(formwright_storage::Error::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    let status = match transfer {
        Some(Transfer::Pose(source)) => {
            if session.copy_pose_from(&source)?.geometry {
                "Pose copied; F5 saves, Z undoes".to_owned()
            } else {
                "Pose already matches".to_owned()
            }
        }
        Some(Transfer::Expression(source)) => {
            if session.copy_expression_from(&source)?.geometry {
                "Expression copied; F5 saves, Z undoes".to_owned()
            } else {
                "Expression already matches".to_owned()
            }
        }
        Some(Transfer::Shape(source, region)) => {
            let label = match region {
                ShapeRegion::Body => "Body shape",
                ShapeRegion::Face => "Face shape",
            };
            if session.copy_shape_from(&source, region)?.geometry {
                format!("{label} copied; F5 saves, Z undoes")
            } else {
                format!("{label} already matches")
            }
        }
        None => String::new(),
    };
    let ev = EventLoop::new()?;
    ev.set_control_flow(ControlFlow::Wait);
    let mut app = App {
        window: None,
        gpu: None,
        session,
        project,
        export,
        selected: 0,
        pose_page: 0,
        fine: false,
        shape_group: panel::ShapeGroup::All,
        dragging: false,
        cursor: None,
        status,
        failed: false,
        discard_armed: false,
    };
    ev.run_app(&mut app)?;
    if app.failed {
        Err("Unable to initialize viewport".into())
    } else {
        Ok(())
    }
}
