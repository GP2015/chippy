mod audio;
mod visual;

use crate::{
    app::{
        audio::AudioEngine,
        visual::{Colours, VisualEngine},
    },
    cfg::RuntimeConfig,
};
use core::time::Duration;
use emucore::{Emulator, U4};
use std::time::Instant;
use tracing::error;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow},
    window::WindowId,
};

const FRAME_LENGTH: Duration = Duration::from_nanos(10u64.pow(9) / 60);

pub struct App {
    cfg: RuntimeConfig,
    emu: Emulator,
    vis: Option<VisualEngine>,
    audio: Option<AudioEngine>,
    prev_frame_time: Instant,
    curr_frame_time: Instant,
    cpu_accumulator: Duration,
}

impl App {
    pub fn new(cfg: RuntimeConfig, emu: Emulator) -> Self {
        let audio = AudioEngine::new(cfg.audio)
            .inspect_err(|e| error!("{e}"))
            .ok();

        let now = Instant::now();

        Self {
            cfg,
            emu,
            vis: None,
            audio,
            prev_frame_time: now,
            curr_frame_time: now,
            cpu_accumulator: Duration::ZERO,
        }
    }

    fn update_emu(&mut self) {
        let elapsed = self.curr_frame_time.duration_since(self.prev_frame_time);
        self.cpu_accumulator += elapsed;

        let cpu_tick = Duration::from_secs_f64(1.0 / self.cfg.instructions_per_second);

        while self.cpu_accumulator >= cpu_tick {
            self.emu.tick_cpu();
            self.cpu_accumulator -= cpu_tick;
        }

        self.emu.tick_timers();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.vis.is_some() {
            return;
        }

        let colours = Colours {
            border: self.cfg.screen_border_color,
            inactive: self.cfg.pixel_color_when_inactive,
            active: self.cfg.pixel_color_when_active,
        };

        self.vis = Some(match VisualEngine::new(event_loop, colours) {
            Ok(v) => v,
            Err(e) => {
                error!("{e}");
                event_loop.exit();
                return;
            }
        });

        self.curr_frame_time = Instant::now();
        let next_frame_time = self.curr_frame_time + FRAME_LENGTH;
        event_loop.set_control_flow(ControlFlow::WaitUntil(next_frame_time));
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let next_frame_time = self.curr_frame_time + FRAME_LENGTH;
        event_loop.set_control_flow(ControlFlow::WaitUntil(next_frame_time));

        if Instant::now() >= next_frame_time
            && let Some(vis) = &self.vis
        {
            vis.request_redraw();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),

            WindowEvent::RedrawRequested => {
                self.prev_frame_time = self.curr_frame_time;
                self.curr_frame_time = Instant::now();

                self.update_emu();

                if let Some(audio) = &self.audio {
                    if self.emu.buzzer_playing() {
                        audio.play();
                    } else {
                        audio.pause();
                    }
                }

                if let Some(vis) = &mut self.vis {
                    vis.update_surface_size();
                    vis.render(self.emu.framebuffer());
                }
            }

            WindowEvent::Resized(new_size) => {
                if let Some(vis) = &mut self.vis {
                    vis.set_surface_size(new_size.width, new_size.height);
                }
            }

            WindowEvent::KeyboardInput {
                device_id: _,
                event,
                is_synthetic: _,
            } => {
                if let Some(raw_idx) = self
                    .cfg
                    .key_bindings
                    .iter()
                    .position(|k| *k == event.logical_key)
                {
                    #[allow(clippy::cast_possible_truncation)]
                    let idx = U4::new(raw_idx as u8).expect("must be valid");

                    let down = match event.state {
                        ElementState::Pressed => true,
                        ElementState::Released => false,
                    };

                    self.emu.set_key(idx, down);
                }
            }
            _ => (),
        }
    }
}
