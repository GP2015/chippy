#![no_std]
extern crate alloc;
extern crate std;

mod app;
mod cfg;

use crate::{app::App, cfg::Config};
use alloc::string::String;
use anyhow::{Result, anyhow, bail};
use clap::Parser;
use emucore::Emulator;
use mimalloc::MiMalloc;
use std::{fs, io};
use tracing::{error, level_filters::LevelFilter};
use tracing_subscriber::EnvFilter;
use winit::event_loop::EventLoop;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

#[derive(Clone, Debug, Eq, Hash, Parser, PartialEq)]
#[command(version, about, long_about = None)]
struct Args {
    program_path: String,
}

fn init_tracing() {
    let filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::WARN.into())
        .from_env_lossy();

    tracing_subscriber::fmt()
        .with_writer(io::stderr)
        .with_env_filter(filter)
        .init();
}

fn run() -> Result<()> {
    let args = Args::parse();

    let cfg = Config::parse()?;

    let program = match fs::read(&args.program_path) {
        Ok(p) => p,
        Err(e) => bail!("Failed to read program file at {}: {e}", args.program_path),
    };

    let emu = Emulator::new(cfg.core, &program)?;

    let mut app = App::new(cfg.runtime, emu);

    let event_loop = EventLoop::with_user_event()
        .build()
        .map_err(|e| anyhow!("Event loop creation failed: {e}"))?;

    event_loop
        .run_app(&mut app)
        .map_err(|e| anyhow!("Event loop error occurred: {e}"))
}

fn main() {
    init_tracing();

    if let Err(e) = run() {
        error!("{e}");
    }
}
