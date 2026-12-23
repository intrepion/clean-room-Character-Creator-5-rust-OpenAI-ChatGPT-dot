#![cfg(not(target_arch = "wasm32"))]
use formwright_engine::{Appearance, Character, Command, Editor};
use formwright_geometry::character_scene;
use formwright_render::{Camera, Frame, Renderer, Uploaded, prepare};
use std::{sync::mpsc, time::Duration};

fn read_frame(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &mut Renderer,
    mesh: &Uploaded,
    size: [u32; 2],
    camera: Camera,
    viewport_width: Option<u32>,
) -> Vec<u8> {
    let [width, height] = size;
    let extent = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("offscreen studio"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let target = texture.create_view(&Default::default());
    let row = (width * 4).div_ceil(256) * 256;
    let read = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("test readback"),
        size: u64::from(row) * u64::from(height),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    assert!(!renderer.render(
        Frame {
            device,
            queue,
            encoder: &mut encoder,
            target: &target,
            size: [0, height],
            camera
        },
        mesh
    ));
    assert!(!renderer.render(
        Frame {
            device,
            queue,
            encoder: &mut encoder,
            target: &target,
            size: [device.limits().max_texture_dimension_2d + 1, height],
            camera
        },
        mesh
    ));
    assert!(!renderer.render(
        Frame {
            device,
            queue,
            encoder: &mut encoder,
            target: &target,
            size: [width, device.limits().max_texture_dimension_2d + 1],
            camera
        },
        mesh
    ));
    if let Some(viewport_width) = viewport_width {
        for invalid in [0, width + 1] {
            assert!(!renderer.render_viewport(
                Frame {
                    device,
                    queue,
                    encoder: &mut encoder,
                    target: &target,
                    size,
                    camera
                },
                mesh,
                invalid
            ));
        }
        assert!(renderer.render_viewport(
            Frame {
                device,
                queue,
                encoder: &mut encoder,
                target: &target,
                size,
                camera
            },
            mesh,
            viewport_width
        ));
    } else {
        assert!(renderer.render(
            Frame {
                device,
                queue,
                encoder: &mut encoder,
                target: &target,
                size,
                camera
            },
            mesh
        ));
    }
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &read,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(height),
            },
        },
        extent,
    );
    let submission = queue.submit([encoder.finish()]);
    let (tx, rx) = mpsc::channel();
    read.map_async(wgpu::MapMode::Read, .., move |r| {
        let _ = tx.send(r);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: Some(submission.expect("render submission accepted")),
            timeout: Some(Duration::from_secs(30)),
        })
        .unwrap();
    rx.recv_timeout(Duration::from_secs(5)).unwrap().unwrap();
    let mapped = read.slice(..).get_mapped_range().unwrap();
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for line in mapped.chunks(row as usize) {
        pixels.extend_from_slice(&line[..(width * 4) as usize]);
    }
    drop(mapped);
    read.unmap();
    pixels
}
fn foreground(p: &[u8]) -> usize {
    let background = &p[..4];
    p.as_chunks::<4>()
        .0
        .iter()
        .filter(|x| x.as_slice() != background)
        .count()
}
#[test]
#[ignore = "Requires real or software GPU; run explicitly on controlled GPU or Mesa CI"]
fn actual_wgpu_offscreen_orbit_edit_and_resize() {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .expect("a usable GPU adapter is required");
    println!("adapter {:?}", adapter.get_info());
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_limits: wgpu::Limits::downlevel_defaults(),
        ..Default::default()
    }))
    .unwrap();
    let scene = character_scene(&Character::default()).unwrap();
    let mesh = Uploaded::new(&device, &prepare(&scene).unwrap());
    let mut renderer = Renderer::new(&device, wgpu::TextureFormat::Rgba8UnormSrgb);
    let camera = Camera::default();
    let front = read_frame(
        &device,
        &queue,
        &mut renderer,
        &mesh,
        [256, 256],
        camera,
        None,
    );
    assert!(foreground(&front) > 1200);
    let orbit = read_frame(
        &device,
        &queue,
        &mut renderer,
        &mesh,
        [256, 256],
        Camera {
            yaw: 0.75,
            ..camera
        },
        None,
    );
    assert!(foreground(&orbit) > 1000);
    assert!(orbit != front);
    let framed_hand = |renderer: &mut Renderer, view| {
        read_frame(
            &device,
            &queue,
            renderer,
            &mesh,
            [256, 256],
            Camera {
                distance: 0.60,
                ..camera
            }
            .aim(view, &Character::default()),
            None,
        )
    };
    let left = framed_hand(&mut renderer, formwright_render::Inspection::LeftHand);
    let right = framed_hand(&mut renderer, formwright_render::Inspection::RightHand);
    assert_ne!(left, right);
    assert_ne!(left, front);
    for hand in [&left, &right] {
        let n = (96..160)
            .flat_map(|y| (96..160).map(move |x| (y * 256 + x) * 4))
            .filter(|&i| hand[i] > 100 && hand[i] > hand[i + 1] && hand[i + 1] > hand[i + 2])
            .count();
        assert!(n > 500, "hand not centered: {n} skin pixels");
    }
    assert_eq!(
        read_frame(
            &device,
            &queue,
            &mut renderer,
            &mesh,
            [256, 256],
            camera,
            None
        ),
        front
    );

    let mut editor = Editor::default();
    editor
        .apply(Command::SetAppearance(Appearance::Skin, 5))
        .unwrap();
    let colored = Uploaded::new(
        &device,
        &prepare(&character_scene(editor.character()).unwrap()).unwrap(),
    );
    let recolored = read_frame(
        &device,
        &queue,
        &mut renderer,
        &colored,
        [256, 256],
        camera,
        None,
    );
    assert!(recolored != front);
    let resized = read_frame(
        &device,
        &queue,
        &mut renderer,
        &colored,
        [320, 256],
        camera,
        None,
    );
    assert!(foreground(&resized) > 1000);
    assert_eq!(resized.len(), 320 * 256 * 4);
    let region = read_frame(
        &device,
        &queue,
        &mut renderer,
        &mesh,
        [320, 256],
        camera,
        Some(200),
    );
    assert!(foreground(&region) > 900);
    let background = &region[..4];
    for row in region.as_chunks::<{ 320 * 4 }>().0 {
        assert!(
            row[200 * 4..]
                .as_chunks::<4>()
                .0
                .iter()
                .all(|pixel| pixel.as_slice() == background)
        );
    }
    // The scene remains centered in the left region, not beneath the panel.
    let mut xs = Vec::new();
    for row in region.as_chunks::<{ 320 * 4 }>().0 {
        for (x, pixel) in row.as_chunks::<4>().0.iter().enumerate() {
            if pixel.as_slice() != background {
                xs.push(x);
            }
        }
    }
    assert!((xs.iter().sum::<usize>() as f32 / xs.len() as f32 - 100.).abs() < 5.);

    if let Some(path) = std::env::var_os("FORMWRIGHT_TEST_PPM") {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .unwrap();
        f.write_all(b"P6\n256 256\n255\n").unwrap();
        for pixel in front.as_chunks::<4>().0 {
            f.write_all(&pixel[..3]).unwrap();
        }
    }
}
