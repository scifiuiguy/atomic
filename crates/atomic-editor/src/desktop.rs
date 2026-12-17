//! wgpu desktop viewer (minimal hull wireframes + splines + pulse tint).

use crate::control::{self, Notice};
use crate::session::EditorSession;
use crate::snapshot::GraphSnapshot;
use anyhow::Result;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

pub fn run_desktop(session: EditorSession) -> Result<()> {
    let session = Arc::new(Mutex::new(session));
    let published = Arc::new(Mutex::new(session.lock().unwrap().capture_snapshot()));
    let layout_requested = Arc::new(AtomicBool::new(false));
    let extra_steps = Arc::new(AtomicU32::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let notice = Arc::new(Mutex::new(Notice::default()));
    let bind = std::env::var("ATOMIC_CONTROL_BIND").unwrap_or_else(|_| control::DEFAULT_BIND.to_string());
    if let Err(e) = control::serve(&bind, Arc::clone(&session), Arc::clone(&notice)) {
        eprintln!("atomic-editor: control bind failed: {e}");
    }
    spawn_sim(
        Arc::clone(&session),
        Arc::clone(&published),
        Arc::clone(&layout_requested),
        Arc::clone(&extra_steps),
        Arc::clone(&stop),
    );
    let loop_ = EventLoop::new()?;
    let mut app = EditorApp {
        published,
        layout_requested,
        extra_steps,
        stop,
        notice,
        window: None,
        state: None,
    };
    loop_.run_app(&mut app)?;
    Ok(())
}

fn spawn_sim(
    session: Arc<Mutex<EditorSession>>,
    published: Arc<Mutex<GraphSnapshot>>,
    layout_requested: Arc<AtomicBool>,
    extra_steps: Arc<AtomicU32>,
    stop: Arc<AtomicBool>,
) {
    thread::Builder::new()
        .name("atomic-sim".into())
        .spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                let snap = {
                    let mut s = session.lock().unwrap();
                    if layout_requested.swap(false, Ordering::Relaxed) {
                        let _ = s.layout_cluster();
                    }
                    let extra = extra_steps.swap(0, Ordering::Relaxed);
                    if extra > 0 {
                        s.run_pulse_steps(extra as usize);
                    }
                    s.tick_pulse();
                    s.capture_snapshot()
                };
                *published.lock().unwrap() = snap;
                thread::sleep(Duration::from_millis(16));
            }
        })
        .expect("sim thread");
}

struct EditorApp {
    published: Arc<Mutex<GraphSnapshot>>,
    layout_requested: Arc<AtomicBool>,
    extra_steps: Arc<AtomicU32>,
    stop: Arc<AtomicBool>,
    notice: Arc<Mutex<Notice>>,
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
                        .with_title("Atomic Editor (0.6)")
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
            WindowEvent::CloseRequested => {
                self.stop.store(true, Ordering::Relaxed);
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                if let Some(state) = &mut self.state {
                    state.resize(size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => {
                if let (Some(window), Some(state)) = (&self.window, &mut self.state) {
                    let snap = self.published.lock().unwrap().clone();
                    state.update_scene(&snap, &self.notice);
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
                    self.extra_steps.fetch_add(3, Ordering::Relaxed);
                }
                if event.logical_key == Key::Character("l".into()) {
                    self.layout_requested.store(true, Ordering::Relaxed);
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // Return to the OS between frames so WSLg can move, resize, and close the window.
        // A blocking vsync wait inside RedrawRequested never reads those events.
        event_loop.set_control_flow(ControlFlow::WaitUntil(
            Instant::now() + Duration::from_millis(16),
        ));
        let play = {
            let mut n = self.notice.lock().expect("notice");
            if n.beep_pending {
                n.beep_pending = false;
                true
            } else {
                false
            }
        };
        if play {
            control::play_beep();
        }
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
        // Vulkan only. Dozen is the WSL GPU path; an OpenGL surface would reject it.
        // Dozen reports Vulkan conformance 0, which wgpu hides unless this flag is set.
        let instance_desc = wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN,
            flags: wgpu::InstanceFlags::from_build_config()
                .with_env()
                .union(wgpu::InstanceFlags::ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER),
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
            .await;
        let adapter = match adapter {
            Some(adapter) => adapter,
            None => {
                for candidate in instance.enumerate_adapters(wgpu::Backends::VULKAN) {
                    let info = candidate.get_info();
                    eprintln!(
                        "wgpu candidate: {} backend={:?} device_type={:?} surface={}",
                        info.name,
                        info.backend,
                        info.device_type,
                        candidate.is_surface_supported(&surface)
                    );
                }
                instance
                    .request_adapter(&wgpu::RequestAdapterOptions {
                        power_preference: wgpu::PowerPreference::HighPerformance,
                        compatible_surface: None,
                        force_fallback_adapter: false,
                    })
                    .await
                    .expect("adapter")
            }
        };
        let info = adapter.get_info();
        eprintln!(
            "wgpu adapter: {} backend={:?} device_type={:?}",
            info.name, info.backend, info.device_type
        );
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
        let present_mode = [wgpu::PresentMode::AutoNoVsync, wgpu::PresentMode::Mailbox, wgpu::PresentMode::Immediate]
            .into_iter()
            .find(|mode| caps.present_modes.contains(mode))
            .unwrap_or(wgpu::PresentMode::AutoVsync);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 1,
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

    fn update_scene(&mut self, _snap: &crate::snapshot::GraphSnapshot, notice: &Mutex<Notice>) {
        let now = Instant::now();
        let n = notice.lock().expect("notice");
        if n.flash_until.is_some_and(|t| now < t) {
            self.clear = wgpu::Color {
                r: 0.75,
                g: 0.95,
                b: 1.0,
                a: 1.0,
            };
            return;
        }
        if n.tool_until.is_some_and(|t| now < t) {
            let nodes = _snap.graph.nodes.len() as f64;
            self.clear = wgpu::Color {
                r: 0.04,
                g: (0.28 + nodes * 0.03).min(0.7),
                b: 0.10,
                a: 1.0,
            };
            return;
        }
        drop(n);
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