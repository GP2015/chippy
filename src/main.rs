#![no_std]
#![warn(clippy::pedantic, clippy::nursery)]
extern crate alloc;
extern crate std;

mod common;
mod config;
mod cpu;
mod gpu;
mod input;
mod ram;
mod timer;
mod window;

use crate::{
    cpu::Cpu,
    gpu::Gpu,
    input::InputManager,
    ram::Ram,
    timer::{DelayTimer, SoundTimer},
    window::WindowManager,
};
use alloc::{string::String, sync::Arc};
use clap::Parser;
use core::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use tracing::{error, info, level_filters::LevelFilter};
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};
use winit::event_loop::{ControlFlow, EventLoop};

#[derive(Clone, Debug, Eq, Hash, Parser, PartialEq)]
#[command(version, about, long_about = None)]
struct Args {
    program_path: String,
}

#[derive(Clone)]
struct Components {
    active: Arc<AtomicBool>,
    cpu: Arc<Cpu>,
    gpu: Arc<Gpu>,
    ram: Arc<Ram>,
    delay_timer: Arc<DelayTimer>,
    sound_timer: Arc<SoundTimer>,
    input_manager: Arc<InputManager>,
}

fn init_logging() {
    let filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .from_env_lossy();

    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(filter)
        .init();
}

fn main() {
    init_logging();

    info!("Starting emulator...");

    let args = Args::parse();

    let Some(comps) = create_components() else {
        info!("Stopping emulator...");
        return;
    };

    comps.ram.load_program(&args.program_path);

    let mut window_manager = WindowManager::new(
        comps.active.clone(),
        comps.gpu.clone(),
        comps.input_manager.clone(),
    );

    let event_loop = match EventLoop::new() {
        Ok(l) => l,
        Err(e) => {
            error!("Failed to create event loop ({e}).");
            return;
        }
    };

    event_loop.set_control_flow(ControlFlow::Poll);

    let handles = [
        thread::spawn(move || comps.delay_timer.run()),
        thread::spawn(move || comps.sound_timer.run()),
        thread::spawn(move || comps.cpu.run()),
    ];

    if let Err(e) = event_loop.run_app(&mut window_manager) {
        error!("Window manager event loop failed ({e}).");
        comps.active.store(false, Ordering::Release);
    }

    if cfg!(debug_assertions) {
        assert!(
            !comps.active.load(Ordering::Relaxed),
            "Event loop should not have exited while active is high."
        );
    }

    for handle in handles {
        handle.join().unwrap();
    }

    info!("Stopping emulator...");
}

fn create_components() -> Option<Components> {
    let config = config::generate_configs()?;
    let active = Arc::new(AtomicBool::new(true));
    let delay_timer = DelayTimer::new(active.clone());
    let sound_timer = SoundTimer::try_new(active.clone(), &config.sound_timer)?;
    let input_manager = InputManager::try_new(active.clone(), config.input);
    let ram = Ram::try_new(active.clone(), config.ram)?;
    let gpu = Gpu::new(active.clone(), config.gpu);
    let cpu = Cpu::try_new(
        active.clone(),
        config.cpu,
        gpu.clone(),
        ram.clone(),
        delay_timer.clone(),
        sound_timer.clone(),
        input_manager.clone(),
    )?;

    Some(Components {
        active,
        cpu,
        gpu,
        ram,
        delay_timer,
        sound_timer,
        input_manager,
    })
}
