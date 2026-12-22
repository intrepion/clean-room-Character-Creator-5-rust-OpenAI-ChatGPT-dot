//! Canvas surface and shared raw-wgpu renderer. Rebuild GPU geometry only when
//! the actual character changes. The browser schedules redraws on demand.
use crate::BrowserModel;
use formwright_engine::Character;
use formwright_geometry::character_scene;
use formwright_render::{Camera, Frame, Renderer, Uploaded, prepare};
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

#[wasm_bindgen]
pub struct BrowserStudio {
    canvas: HtmlCanvasElement,
    instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    mesh: Option<Uploaded>,
    displayed: Option<Character>,
    backend: String,
}

fn error(message: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&message.to_string())
}

#[wasm_bindgen]
impl BrowserStudio {
    pub async fn create(
        canvas: HtmlCanvasElement,
        use_webgl: bool,
    ) -> Result<BrowserStudio, JsValue> {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = if use_webgl {
            wgpu::Backends::GL
        } else {
            wgpu::Backends::BROWSER_WEBGPU
        };
        let instance = wgpu::Instance::new(desc);
        let surface = instance
            .create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone()))
            .map_err(error)?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(error)?;
        let backend = match adapter.get_info().backend {
            wgpu::Backend::BrowserWebGpu => "WebGPU",
            wgpu::Backend::Gl => "WebGL2",
            _ => "Unknown",
        }
        .to_owned();
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                required_limits: wgpu::Limits::downlevel_webgl2_defaults(),
                ..Default::default()
            })
            .await
            .map_err(error)?;
        let config = surface
            .get_default_config(&adapter, canvas.width().max(1), canvas.height().max(1))
            .ok_or_else(|| error("No canvas surface configuration"))?;
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        surface.configure(&device, &config);
        let renderer = Renderer::new(&device, config.format);
        if let Some(failure) = scope.pop().await {
            return Err(error(failure));
        }
        Ok(Self {
            canvas,
            instance,
            surface,
            device,
            queue,
            config,
            renderer,
            mesh: None,
            displayed: None,
            backend,
        })
    }
    pub fn backend(&self) -> String {
        self.backend.clone()
    }
    pub fn draw(
        &mut self,
        model: &BrowserModel,
        yaw: f32,
        pitch: f32,
        distance: f32,
    ) -> Result<bool, JsValue> {
        let size = [self.canvas.width(), self.canvas.height()];
        let max = self.device.limits().max_texture_dimension_2d;
        if size[0] == 0 || size[1] == 0 || size[0] > max || size[1] > max {
            return Ok(false);
        }
        let camera = Camera {
            yaw,
            pitch,
            distance,
            ..Default::default()
        };
        if camera.uniform(size[0], size[1]).is_none() {
            return Ok(false);
        }
        if self.config.width != size[0] || self.config.height != size[1] {
            self.config.width = size[0];
            self.config.height = size[1];
            self.surface.configure(&self.device, &self.config);
        }
        let character = model.editor.character();
        if self.displayed.as_ref() != Some(character) {
            let scene =
                character_scene(character).ok_or_else(|| error("Invalid character scene"))?;
            let data = prepare(&scene).ok_or_else(|| error("Invalid render mesh"))?;
            self.mesh = Some(Uploaded::new(&self.device, &data));
            self.displayed = Some(character.clone());
        }
        use wgpu::CurrentSurfaceTexture::*;
        let (texture, suboptimal) = match self.surface.get_current_texture() {
            Success(t) => (t, false),
            Suboptimal(t) => (t, true),
            Timeout | Occluded => return Ok(false),
            Outdated => {
                self.surface.configure(&self.device, &self.config);
                return Ok(false);
            }
            Lost => {
                self.surface = self
                    .instance
                    .create_surface(wgpu::SurfaceTarget::Canvas(self.canvas.clone()))
                    .map_err(error)?;
                self.surface.configure(&self.device, &self.config);
                return Ok(false);
            }
            Validation => return Err(error("Canvas validation failed")),
        };
        let target = texture.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        if !self.renderer.render(
            Frame {
                device: &self.device,
                queue: &self.queue,
                encoder: &mut encoder,
                target: &target,
                size,
                camera,
            },
            self.mesh.as_ref().ok_or_else(|| error("No geometry"))?,
        ) {
            return Ok(false);
        }
        self.queue.submit([encoder.finish()]);
        self.queue.present(texture);
        if suboptimal {
            self.surface.configure(&self.device, &self.config);
        }
        Ok(true)
    }
}
