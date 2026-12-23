//! Canvas surface and shared raw-wgpu renderer. Rebuild GPU geometry only when
//! the actual character changes. The browser schedules redraws on demand.
use crate::BrowserModel;
use formwright_engine::Character;
use formwright_geometry::character_scene;
use formwright_render::{Camera, Frame, Renderer, Uploaded, prepare};
use std::sync::{Arc, Mutex};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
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
    lost: Arc<Mutex<Option<String>>>,
    light: formwright_render::StudioLight,
}

fn error(message: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&message.to_string())
}

// Verify real GPU execution, not just adapter creation. A single
// canvas pixel is independent of character geometry.
// This runs only on the experimental WebGPU path, after canvas acquisition.
async fn verify_gpu(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    surface: &wgpu::Surface<'_>,
    format: wgpu::TextureFormat,
) -> Result<(), JsValue> {
    // Read from the actual browser surface. An offscreen texture could pass
    // even though the browser cannot present a canvas.
    let frame = match surface.get_current_texture() {
        wgpu::CurrentSurfaceTexture::Success(frame)
        | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
        other => return Err(error(format!("WebGPU readiness surface: {other:?}"))),
    };
    let target = frame.texture.create_view(&Default::default());
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Readiness readback"),
        size: 256,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Readiness clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.25,
                        g: 0.5,
                        b: 0.75,
                        a: 1.,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
    }
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &frame.texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(256),
                rows_per_image: Some(1),
            },
        },
        wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    queue.present(frame);
    let promise = js_sys::Promise::new(&mut |resolve, reject| {
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, move |result| match result {
            Ok(()) => {
                let _ = resolve.call0(&JsValue::UNDEFINED);
            }
            Err(e) => {
                let _ = reject.call1(&JsValue::UNDEFINED, &error(e));
            }
        });
    });
    JsFuture::from(promise).await?;
    let mapped = buffer.slice(..).get_mapped_range().map_err(error)?;
    let expected = if format == wgpu::TextureFormat::Bgra8Unorm {
        [191u8, 128, 64, 255]
    } else {
        [64u8, 128, 191, 255]
    };
    let correct = mapped[..4]
        .iter()
        .zip(expected)
        .all(|(&a, b)| a.abs_diff(b) <= 1);
    drop(mapped);
    buffer.unmap();
    if !correct {
        return Err(error("WebGPU readiness returned incorrect pixels"));
    }
    Ok(())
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
        let lost = Arc::new(Mutex::new(None));
        let callback = lost.clone();
        device.set_device_lost_callback(move |reason, message| {
            if let Ok(mut state) = callback.lock() {
                *state = Some(format!("{reason:?}: {message}"));
            }
        });
        let mut config = surface
            .get_default_config(&adapter, canvas.width().max(1), canvas.height().max(1))
            .ok_or_else(|| error("No canvas surface configuration"))?;
        // Browser GPUCanvasConfiguration accepts COPY_SRC. wgpu's web
        // capability report currently advertises only RENDER_ATTACHMENT;
        // use the explicitly supported WebGPU usage for this checked probe.
        if backend == "WebGPU" {
            config.usage |= wgpu::TextureUsages::COPY_SRC;
        }
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        surface.configure(&device, &config);
        let renderer = Renderer::new(&device, config.format);
        if let Some(failure) = scope.pop().await {
            return Err(error(failure));
        }
        if backend == "WebGPU"
            && let Err(failure) = verify_gpu(&device, &queue, &surface, config.format).await
        {
            device.destroy();
            return Err(failure);
        }
        if let Some(failure) = lost.lock().map_err(error)?.as_ref() {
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
            lost,
            light: formwright_render::StudioLight::Studio,
        })
    }
    pub fn backend(&self) -> String {
        self.backend.clone()
    }
    pub fn set_light(&mut self, index: u8) -> bool {
        let Some(&light) = formwright_render::StudioLight::ALL.get(index as usize) else {
            return false;
        };
        let changed = self.light != light;
        self.light = light;
        changed
    }
    pub fn draw(
        &mut self,
        model: &BrowserModel,
        yaw: f32,
        pitch: f32,
        distance: f32,
        inspection: u8,
        orthographic: bool,
    ) -> Result<bool, JsValue> {
        if let Some(failure) = self.lost.lock().map_err(error)?.as_ref() {
            return Err(error(failure));
        }
        let size = [self.canvas.width(), self.canvas.height()];
        let max = self.device.limits().max_texture_dimension_2d;
        if size[0] == 0 || size[1] == 0 || size[0] > max || size[1] > max {
            return Ok(false);
        }
        let view = match inspection {
            0 => formwright_render::Inspection::Body,
            1 => formwright_render::Inspection::Face,
            2 => formwright_render::Inspection::LeftHand,
            3 => formwright_render::Inspection::RightHand,
            4 => formwright_render::Inspection::LeftFoot,
            5 => formwright_render::Inspection::RightFoot,
            6 => formwright_render::Inspection::LowerBody,
            _ => return Ok(false),
        };
        let camera = Camera {
            yaw,
            pitch,
            distance,
            orthographic,
            light: self.light,
            ..Camera::default()
        }
        .aim(view, model.editor.display_character());
        if camera.uniform(size[0], size[1]).is_none() {
            return Ok(false);
        }
        if self.config.width != size[0] || self.config.height != size[1] {
            self.config.width = size[0];
            self.config.height = size[1];
            self.surface.configure(&self.device, &self.config);
        }
        let character = model.editor.display_character();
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
