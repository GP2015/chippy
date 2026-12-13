#![no_std]
#![allow(clippy::missing_errors_doc)]
extern crate alloc;

mod config;
mod emu;

pub use crate::{
    config::{Config, CpuConfig, GpuConfig, RamConfig},
    emu::Emulator,
};
