use crate::cfg::RamConfig;
use alloc::{boxed::Box, vec::Vec};
use anyhow::{Result, bail};
use log::warn;

const STACK_SIZE: u8 = 16;
const HEAP_SIZE: u16 = 0x1000;

pub const PROGRAM_ADDRESS: u16 = 0x200;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Ram {
    cfg: RamConfig,
    heap: [u8; HEAP_SIZE as usize],
    stack: [u16; STACK_SIZE as usize],
    stack_ptr: u8,
}

impl Ram {
    pub fn new(cfg: RamConfig, program: &[u8]) -> Result<Self> {
        if cfg.font_starting_address > 0xFB0 {
            bail!("The starting address of the font data cannot be greater than 0xFB0.");
        }

        let faddr = cfg.font_starting_address as usize;
        let paddr = PROGRAM_ADDRESS as usize;

        if paddr.saturating_add(program.len()) > HEAP_SIZE as usize {
            bail!("Program is too large to fit in RAM.");
        }

        let mut heap = [0; HEAP_SIZE as usize];
        heap[faddr..faddr + 80].copy_from_slice(cfg.font_data.as_flattened());
        heap[paddr..paddr + program.len()].copy_from_slice(program);

        Ok(Self {
            heap,
            stack: [0; STACK_SIZE as usize],
            stack_ptr: 0,
            cfg,
        })
    }

    pub fn hex_digit_address(&self, digit: u8) -> u16 {
        self.cfg.font_starting_address + (u16::from(digit) * 5)
    }

    pub fn write_bytes(&mut self, vals: &[u8], addr: u16) {
        if addr as usize + vals.len() > HEAP_SIZE as usize {
            warn!(
                "Heap write overflowed across boundary by writing {} bytes to {addr:x}",
                vals.len()
            );

            let count_pre_split = (HEAP_SIZE - addr) as usize;
            let count_post_split = vals.len() - count_pre_split;

            self.heap[addr as usize..].copy_from_slice(&vals[..count_pre_split]);
            self.heap[..count_post_split].copy_from_slice(&vals[count_pre_split..]);
        } else {
            self.heap[addr as usize..addr as usize + vals.len()].copy_from_slice(vals);
        }
    }

    pub fn read_byte(&self, addr: u16) -> u8 {
        if addr >= HEAP_SIZE {
            warn!("Heap read overflowed across boundary by reading byte at {addr:x}");
        }

        self.heap[(addr as usize) % 0x1000]
    }

    pub fn read_bytes(&self, addr: u16, count: u16) -> Box<[u8]> {
        if addr + count > HEAP_SIZE {
            warn!("Heap read overflowed across boundary by reading {count} bytes from {addr:x}");

            let count_pre_split = HEAP_SIZE - addr;
            let count_post_split = count - count_pre_split;

            let mut bytes = Vec::with_capacity(count as usize);
            bytes.extend_from_slice(&self.heap[addr as usize..]);
            bytes.extend_from_slice(&self.heap[..count_post_split as usize]);

            bytes.into_boxed_slice()
        } else {
            self.heap[addr as usize..(addr + count) as usize].into()
        }
    }

    pub fn push_to_stack(&mut self, val: u16) {
        if self.stack_ptr == STACK_SIZE {
            warn!("Stack overflowed on push");
            self.stack[0] = val;
            self.stack_ptr = 1;
        } else {
            self.stack[self.stack_ptr as usize] = val;
            self.stack_ptr += 1;
        }
    }

    pub fn pop_from_stack(&mut self) -> u16 {
        if self.stack_ptr == 0 {
            warn!("Stack overflowed on pop");
            self.stack_ptr = STACK_SIZE - 1;
        } else {
            self.stack_ptr -= 1;
        }

        self.stack[self.stack_ptr as usize]
    }
}
