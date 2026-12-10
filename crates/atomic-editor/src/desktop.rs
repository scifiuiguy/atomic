//! wgpu desktop viewer (minimal hull wireframes + splines + pulse tint).

use crate::session::EditorSession;
use anyhow::Result;
use std::sync::{Arc, Mutex};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

pub fn run_desktop(session: EditorSession) -> Result<()> {
    let session = Arc::new(Mutex::new(session));
    let loop_ = EventLoop::new()?;
    let mut app = EditorApp {
        session,
        window: None,
        state: None,
    };
    loop_.run_app(&mut app)?;
    Ok(())
}

struct EditorApp {
    session: Arc<Mutex<EditorSession>>,
    window: Option<Arc<Window>>,
    state: Option<RenderState>,
}

impl ApplicationHandler for EditorApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title("Atomic Editor (0.5)")
                        .with_inner_size(winit::dpi::LogicalSize::new(1280, 720)),
                )
                .unwrap(),
        );
        let state = pollster::block_on(RenderState::new(window.clone()));
        self.window = Some(window);
        self.state = Some(state);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                if let (Some(window), Some(state)) = (&self.window, &mut self.state) {
                    let snap = {
                        let mut s = self.session.lock().unwrap();
                        s.snapshot()
                    };
                    state.update_scene(&snap);
                    match state.render(window) {
                        Ok(()) => {}
                        Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                            let size = window.inner_size();
                            state.resize(size.width, size.height);
                        }
                        Err(wgpu::SurfaceError::Timeout) => {}
                        Err(e) => eprintln!("render error: {e:?}"),
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.logical_key == Key::Named(NamedKey::Escape) {
                    event_loop.exit();
                }
                if event.logical_key == Key::Named(NamedKey::Space) {
                    let mut s = self.session.lock().unwrap();
                    for _ in 0..3 {
                        s.run_pulse_steps(1);
                    }
                    if let Some(w) = &self.window {
                        w.request_redraw();
                    }
                }
                if event.logical_key == Key::Character("l".into()) {
                    let mut s = self.session.lock().unwrap();
                    let _ = s.layout_cluster();
                    if let Some(w) = &self.window {
                        w.request_redraw();
                    }
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }
}

struct RenderState {
    _window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    clear: wgpu::Color,
}

impl RenderState {
    async fn new(window: Arc<Window>) -> Self {
        let size = window.inner_size();
        let instance_desc = wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        };
        let instance = wgpu::Instance::new(&instance_desc);
        let surface = instance
            .create_surface(Arc::clone(&window))
            .expect("surface");
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .expect("adapter");
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default(), None)
            .await
            .expect("device");
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);
        Self {
            _window: window,
            surface,
            device,
            queue,
            config,
            clear: wgpu::Color {
                r: 0.06,
                g: 0.07,
                b: 0.11,
                a: 1.0,
            },
        }
    }

    fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    fn update_scene(&mut self, _snap: &crate::snapshot::GraphSnapshot) {
        // Phase 0.5 bar: pulse tint drives clear color; full instanced hulls next iteration.
        let pulse = _snap.pulse_exec_nodes.len() as f64;
        let t = (pulse * 0.15).sin() * 0.5 + 0.5;
        self.clear = wgpu::Color {
            r: 0.06 + t * 0.08,
            g: 0.07 + t * 0.04,
            b: 0.11 + t * 0.12,
            a: 1.0,
        };
    }

    fn render(&mut self, window: &Window) -> Result<(), wgpu::SurfaceError> {
        let _ = &self._window;
        let frame = self.surface.get_current_texture()?;
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("editor_clear"),
            });
        {
            let _rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("clear_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(self.clear),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
        }
        self.queue.submit(Some(encoder.finish()));
        frame.present();
        let size = window.inner_size();
        if size.width != self.config.width || size.height != self.config.height {
            self.resize(size.width, size.height);
        }
        Ok(())
    }
}