#![no_std]
#![allow(clippy::missing_errors_doc)]
extern crate alloc;
extern crate std;

mod arb_int;
mod cfg;
mod emu;

pub use crate::{
    arb_int::{U4, U12},
    cfg::{Config, CpuConfig, GpuConfig, RamConfig},
    emu::Emulator,
};

pub const HOR_RES: u32 = 64;
pub const VER_RES: u32 = 32;
pub const FRAMEBUFFER_SIZE: usize = (HOR_RES * VER_RES) as usize;
