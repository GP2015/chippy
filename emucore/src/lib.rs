#![no_std]
#![allow(clippy::missing_errors_doc)]
extern crate alloc;

mod config;
mod cpu;
mod gpu;
mod input;
mod ram;
mod timer;

use crate::{
    config::Config,
    cpu::{Cpu, CpuRefs},
    gpu::Gpu,
    input::InputManager,
    ram::Ram,
    timer::Timer,
};
use anyhow::Result;

pub struct Emulator {
    cpu: Cpu,
    ram: Ram,
    gpu: Gpu,
    delay_timer: Timer,
    sound_timer: Timer,
    input_manager: InputManager,
}

impl Emulator {
    pub fn new(raw_config: &str, program: &[u8]) -> Result<Self> {
        let config = Config::new(raw_config)?;

        Ok(Self {
            cpu: Cpu::new(config.cpu)?,
            ram: Ram::new(config.ram, program)?,
            gpu: Gpu::new(config.gpu),
            delay_timer: Timer::new(),
            sound_timer: Timer::new(),
            input_manager: InputManager::new(),
        })
    }

    pub fn tick(&mut self) -> Result<()> {
        let mut cpu_refs = CpuRefs {
            ram: &mut self.ram,
            gpu: &mut self.gpu,
            input_manager: &mut self.input_manager,
            delay_timer: &mut self.delay_timer,
            sound_timer: &mut self.sound_timer,
        };

        self.cpu.tick(&mut cpu_refs)?;
        self.delay_timer.tick();
        self.sound_timer.tick();

        Ok(())
    }
}
