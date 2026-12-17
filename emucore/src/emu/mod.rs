mod gpu;
mod instr;
mod opcode;
mod ram;

use crate::{
    FRAMEBUFFER_SIZE,
    arb_int::{U4, U12},
    cfg::{Config, CpuConfig},
    emu::{gpu::Gpu, instr::Instr, opcode::Opcode, ram::Ram},
};
use alloc::boxed::Box;
use anyhow::Result;
use log::warn;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum NextPressState {
    None,
    Receiving,
    Transmitting,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Emulator {
    cpu_config: CpuConfig,
    pc: u16,
    index: u16,
    v: [u8; 16],

    key_states: [bool; 16],
    newest_key: U4,
    next_press_state: NextPressState,
    x_for_next: U4,

    ram: Ram,
    gpu: Gpu,
    delay_timer: u8,
    sound_timer: u8,
}

impl Emulator {
    pub fn new(cfg: Config, program: &[u8]) -> Result<Self> {
        if !cfg.cpu.use_true_randomness {
            fastrand::seed(cfg.cpu.fake_randomness_seed);
        }

        Ok(Self {
            cpu_config: cfg.cpu,
            pc: ram::PROGRAM_ADDRESS,
            index: 0,
            v: [0; 16],

            key_states: [false; 16],
            newest_key: U4::default(),
            next_press_state: NextPressState::None,
            x_for_next: U4::default(),

            ram: Ram::new(cfg.ram, program)?,
            gpu: Gpu::new(cfg.gpu),
            delay_timer: 0,
            sound_timer: 0,
        })
    }

    #[must_use]
    pub const fn framebuffer(&self) -> &[bool; FRAMEBUFFER_SIZE] {
        self.gpu.framebuffer()
    }

    #[must_use]
    pub const fn is_waiting_for_input(&self) -> bool {
        matches!(self.next_press_state, NextPressState::Receiving)
    }

    #[must_use]
    pub const fn buzzer_playing(&self) -> bool {
        self.sound_timer > 0
    }

    pub fn tick_cpu(&mut self) {
        match self.next_press_state {
            NextPressState::None => {
                let op = self.fetch();

                if let Some(instr) = Instr::from_op(op) {
                    self.execute(instr);
                }
            }
            NextPressState::Receiving => (),
            NextPressState::Transmitting => {
                self.v[*self.x_for_next as usize] = *self.newest_key;
                self.next_press_state = NextPressState::None;
            }
        }
    }

    pub const fn tick_timers(&mut self) {
        self.delay_timer = self.delay_timer.saturating_sub(1);
        self.sound_timer = self.sound_timer.saturating_sub(1);
    }

    pub fn set_key(&mut self, idx: U4, down: bool) {
        self.key_states[*idx as usize] = down;

        if down {
            self.newest_key = idx;

            if matches!(self.next_press_state, NextPressState::Receiving) {
                self.next_press_state = NextPressState::Transmitting;
            }
        }
    }

    fn fetch(&mut self) -> Opcode {
        let i0 = self.ram.read_byte(self.pc);
        let i1 = self.ram.read_byte(self.pc + 1);
        self.inc_pc();
        Opcode::from_u8s(i0, i1)
    }

    fn execute(&mut self, instr: Instr) {
        match instr {
            Instr::Cls => self.cls(),
            Instr::Ret => self.ret(),
            Instr::JpAddr(addr) => self.jp_addr(addr),
            Instr::CallAddr(addr) => self.call_addr(addr),
            Instr::SeVxByte(x, kk) => self.se_vx_byte(x, kk),
            Instr::SneVxByte(x, kk) => self.sne_vx_byte(x, kk),
            Instr::SeVxVy(x, y) => self.se_vx_vy(x, y),
            Instr::LdVxByte(x, kk) => self.ld_vx_byte(x, kk),
            Instr::AddVxByte(x, kk) => self.add_vx_byte(x, kk),
            Instr::LdVxVy(x, y) => self.ld_vx_vy(x, y),
            Instr::OrVxVy(x, y) => self.or_vx_vy(x, y),
            Instr::AndVxVy(x, y) => self.and_vx_vy(x, y),
            Instr::XorVxVy(x, y) => self.xor_vx_vy(x, y),
            Instr::AddVxVy(x, y) => self.add_vx_vy(x, y),
            Instr::SubVxVy(x, y) => self.sub_vx_vy(x, y),
            Instr::ShrVx(x, y) => self.shr_vx(x, y),
            Instr::SubnVxVy(x, y) => self.subn_vx_vy(x, y),
            Instr::ShlVx(x, y) => self.shl_vx(x, y),
            Instr::SneVxVy(x, y) => self.sne_vx_vy(x, y),
            Instr::LdIAddr(addr) => self.ld_i_addr(addr),
            Instr::JpV0Addr(x, addr) => self.jp_v0_addr(x, addr),
            Instr::RndVxByte(x, kk) => self.rnd_vx_byte(x, kk),
            Instr::DrwVxVyNibble(x, y, n) => self.drw_vx_vy_nibble(x, y, n),
            Instr::SkpVx(x) => self.skp_vx(x),
            Instr::SknpVx(x) => self.sknp_vx(x),
            Instr::LdVxDt(x) => self.ld_vx_dt(x),
            Instr::LdVxK(x) => self.ld_vx_k(x),
            Instr::LdDtVx(x) => self.ld_dt_vx(x),
            Instr::LdStVx(x) => self.ld_st_vx(x),
            Instr::AddIVx(x) => self.add_i_vx(x),
            Instr::LdFVx(x) => self.ld_f_vx(x),
            Instr::LdBVx(x) => self.ld_b_vx(x),
            Instr::LdIVx(x) => self.ld_i_vx(x),
            Instr::LdVxI(x) => self.ld_vx_i(x),
        }
    }

    fn inc_pc(&mut self) {
        if self.pc > 0xFFD {
            warn!("Program counter overflowed");
        }

        self.pc = (self.pc + 2) % 0x1000;
    }

    fn inc_index_by(&mut self, value: u16) -> bool {
        let (new_val, overflowed) = self.index.overflowing_add(value);

        if overflowed {
            warn!("Index register overflowed on increment");
        }

        self.index = new_val;
        self.index > 0xFFF
    }

    fn v_up_to(&self, x: usize) -> Box<[u8]> {
        self.v[0..=x].to_vec().into_boxed_slice()
    }

    fn set_v_range(&mut self, reg: u8, vals: &[u8]) {
        self.v[reg as usize..reg as usize + vals.len()].copy_from_slice(vals);
    }

    // --- Instructions ---

    fn cls(&mut self) {
        self.gpu.clear_framebuffer();
    }

    fn ret(&mut self) {
        self.pc = self.ram.pop_from_stack();
    }

    fn jp_addr(&mut self, addr: U12) {
        self.pc = *addr;
    }

    fn call_addr(&mut self, addr: U12) {
        self.ram.push_to_stack(self.pc);
        self.pc = *addr;
    }

    fn se_vx_byte(&mut self, x: U4, kk: u8) {
        if self.v[*x as usize] == kk {
            self.inc_pc();
        }
    }

    fn sne_vx_byte(&mut self, x: U4, kk: u8) {
        if self.v[*x as usize] != kk {
            self.inc_pc();
        }
    }

    fn se_vx_vy(&mut self, x: U4, y: U4) {
        if self.v[*x as usize] == self.v[*y as usize] {
            self.inc_pc();
        }
    }

    fn ld_vx_byte(&mut self, x: U4, kk: u8) {
        self.v[*x as usize] = kk;
    }

    fn add_vx_byte(&mut self, x: U4, kk: u8) {
        self.v[*x as usize] = self.v[*x as usize].wrapping_add(kk);
    }

    fn ld_vx_vy(&mut self, x: U4, y: U4) {
        self.v[*x as usize] = self.v[*y as usize];
    }

    fn or_vx_vy(&mut self, x: U4, y: U4) {
        self.v[*x as usize] |= self.v[*y as usize];

        if self.cpu_config.reset_flag_for_bitwise_operations {
            self.v[0xF] = 0;
        }
    }

    fn and_vx_vy(&mut self, x: U4, y: U4) {
        self.v[*x as usize] &= self.v[*y as usize];

        if self.cpu_config.reset_flag_for_bitwise_operations {
            self.v[0xF] = 0;
        }
    }

    fn xor_vx_vy(&mut self, x: U4, y: U4) {
        self.v[*x as usize] ^= self.v[*y as usize];

        if self.cpu_config.reset_flag_for_bitwise_operations {
            self.v[0xF] = 0;
        }
    }

    fn add_vx_vy(&mut self, x: U4, y: U4) {
        let (val, wrapped) = self.v[*x as usize].overflowing_add(self.v[*y as usize]);
        self.v[*x as usize] = val;
        self.v[0xF] = u8::from(wrapped);
    }

    fn sub_vx_vy(&mut self, x: U4, y: U4) {
        let (val, wrapped) = self.v[*x as usize].overflowing_sub(self.v[*y as usize]);
        self.v[*x as usize] = val;
        self.v[0xF] = u8::from(!wrapped);
    }

    fn shr_vx(&mut self, x: U4, y: U4) {
        let v_used = if self.cpu_config.use_new_shift_instruction {
            self.v[*x as usize]
        } else {
            self.v[*y as usize]
        };

        self.v[*x as usize] = v_used >> 1;
        self.v[0xF] = v_used & 1;
    }

    fn subn_vx_vy(&mut self, x: U4, y: U4) {
        let (val, wrapped) = self.v[*y as usize].overflowing_sub(self.v[*x as usize]);
        self.v[*x as usize] = val;
        self.v[0xF] = u8::from(!wrapped);
    }

    fn shl_vx(&mut self, x: U4, y: U4) {
        let v_used = if self.cpu_config.use_new_shift_instruction {
            self.v[*x as usize]
        } else {
            self.v[*y as usize]
        };

        self.v[*x as usize] = v_used << 1;
        self.v[0xF] = (v_used & 0x80) >> 7;
    }

    fn sne_vx_vy(&mut self, x: U4, y: U4) {
        if self.v[*x as usize] != self.v[*y as usize] {
            self.inc_pc();
        }
    }

    fn ld_i_addr(&mut self, addr: U12) {
        self.index = *addr;
    }

    fn jp_v0_addr(&mut self, x: U4, addr: U12) {
        let new_addr = if self.cpu_config.use_new_jump_instruction {
            u16::from(self.v[*x as usize]) + *addr
        } else {
            u16::from(self.v[0]) + *addr
        };

        if new_addr > 0xFFF {
            warn!("Program counter overflowed jumping to invalid address {new_addr}");
        }

        self.pc = new_addr % 0x1000;
    }

    fn rnd_vx_byte(&mut self, x: U4, kk: u8) {
        self.v[*x as usize] = kk & fastrand::u8(..);
    }

    fn drw_vx_vy_nibble(&mut self, x: U4, y: U4, n: U4) {
        let sprite = self.ram.read_bytes(self.index, u16::from(*n));
        self.v[0xF] = u8::from(self.gpu.draw_sprite(
            &sprite,
            self.v[*x as usize],
            self.v[*y as usize],
        ));
    }

    fn skp_vx(&mut self, x: U4) {
        if self.key_states[self.v[*x as usize] as usize] {
            self.inc_pc();
        }
    }

    fn sknp_vx(&mut self, x: U4) {
        if !self.key_states[self.v[*x as usize] as usize] {
            self.inc_pc();
        }
    }

    fn ld_vx_dt(&mut self, x: U4) {
        self.v[*x as usize] = self.delay_timer;
    }

    const fn ld_vx_k(&mut self, x: U4) {
        self.next_press_state = NextPressState::Receiving;
        self.x_for_next = x;
    }

    fn ld_dt_vx(&mut self, x: U4) {
        self.delay_timer = self.v[*x as usize];
    }

    fn ld_st_vx(&mut self, x: U4) {
        self.sound_timer = self.v[*x as usize];
    }

    fn add_i_vx(&mut self, x: U4) {
        let index_out_of_range = self.inc_index_by(u16::from(self.v[*x as usize]));

        if index_out_of_range && self.cpu_config.set_flag_for_index_overflow {
            self.v[0xF] = 1;
        }
    }

    fn ld_f_vx(&mut self, x: U4) {
        let digit = self.v[*x as usize];

        if digit > 0xF {
            warn!("Reading address of invalid digit {digit}");
        }

        self.index = self.ram.hex_digit_address(digit);
    }

    fn ld_b_vx(&mut self, x: U4) {
        let vx = self.v[*x as usize];
        let bcd = [vx / 100, (vx / 10) % 10, vx % 10];
        self.ram.write_bytes(&bcd, self.index);
    }

    fn ld_i_vx(&mut self, x: U4) {
        self.ram.write_bytes(&self.v_up_to(*x as usize), self.index);

        if self.cpu_config.move_index_with_reads {
            self.inc_index_by(u16::from(*x) + 1);
        }
    }

    fn ld_vx_i(&mut self, x: U4) {
        let bytes = self.ram.read_bytes(self.index, u16::from(*x) + 1);

        self.set_v_range(0, &bytes);

        if self.cpu_config.move_index_with_reads {
            self.inc_index_by(u16::from(*x) + 1);
        }
    }
}
