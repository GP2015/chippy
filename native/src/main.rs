#![no_std]
extern crate alloc;
extern crate std;

use alloc::string::String;
use clap::Parser;
use emucore::Emulator;
use mimalloc::MiMalloc;
use std::fs;
use tracing::{error, subscriber};
use tracing_subscriber::FmtSubscriber;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::WindowId,
};

const CFG_PATH: &str = "config.toml";

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

#[derive(Clone, Debug, Eq, Hash, Parser, PartialEq)]
#[command(version, about, long_about = None)]
struct Args {
    program_path: String,
}

struct WindowManager();

impl ApplicationHandler for WindowManager {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        todo!()
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        todo!()
    }
}

fn main() {
    let subscriber = FmtSubscriber::new();
    subscriber::set_global_default(subscriber).unwrap();

    let args = Args::parse();

    let Ok(raw_config) = fs::read_to_string(CFG_PATH) else {
        error!("Could not read config.toml at {CFG_PATH}");
        return;
    };

    let Ok(program) = fs::read(&args.program_path) else {
        error!("Could not find valid program at {}.", args.program_path);
        return;
    };

    let mut window_manager = WindowManager();

    let event_loop = EventLoop::new().expect("Failed to create event loop.");

    event_loop.set_control_flow(ControlFlow::Poll);

    if let Err(e) = event_loop.run_app(&mut window_manager) {
        error!("Window manager event loop failed ({e}).");
    }

    let emu = match Emulator::new(&raw_config, &program) {
        Ok(e) => e,
        Err(e) => {
            error!("{e}");
            return;
        }
    };
}
