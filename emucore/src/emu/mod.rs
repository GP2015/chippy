mod gpu;
mod instr;
mod opcode;
mod ram;
mod timer;

use crate::{
    CpuConfig,
    config::Config,
    emu::{gpu::Gpu, instr::Instr, opcode::Opcode, ram::Ram, timer::Timer},
};
use alloc::boxed::Box;
use anyhow::Result;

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
    newest_key: u8,
    next_press_state: NextPressState,
    x_for_next: u8,

    ram: Ram,
    gpu: Gpu,
    delay_timer: Timer,
    sound_timer: Timer,
}

impl Emulator {
    pub fn new(config: Config, program: &[u8]) -> Result<Self> {
        if !config.cpu.use_true_randomness {
            fastrand::seed(config.cpu.fake_randomness_seed);
        }

        Ok(Self {
            cpu_config: config.cpu,
            pc: ram::PROGRAM_ADDRESS,
            index: 0,
            v: [0; 16],

            key_states: [false; 16],
            newest_key: 0,
            next_press_state: NextPressState::None,
            x_for_next: 0,

            ram: Ram::new(config.ram, program)?,
            gpu: Gpu::new(config.gpu),
            delay_timer: Timer::new(),
            sound_timer: Timer::new(),
        })
    }

    pub fn tick(&mut self) -> Result<()> {
        self.delay_timer.tick();
        self.sound_timer.tick();

        match self.next_press_state {
            NextPressState::None => {
                let op = self.fetch();
                let instr = Instr::from_op(op)?;
                self.execute(instr);
            }
            NextPressState::Receiving => (),
            NextPressState::Transmitting => {
                self.v[self.x_for_next as usize] = self.newest_key;
                self.next_press_state = NextPressState::None;
            }
        }

        Ok(())
    }

    pub fn set_key(&mut self, idx: u8, down: bool) {
        self.key_states[idx as usize] = down;

        if down {
            self.newest_key = idx;

            if self.next_press_state == NextPressState::Receiving {
                self.next_press_state = NextPressState::Transmitting;
            }
        }
    }

    fn fetch(&mut self) -> Opcode {
        let instruction_bytes = self.ram.read_bytes(self.pc, 2);
        self.pc = (self.pc + 2) % 0x1000;
        Opcode::from_u8s(instruction_bytes[0], instruction_bytes[1])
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

    fn set_pc(&mut self, value: u16) {
        assert!(value <= 0xFFF);
        self.pc = value;
    }

    const fn increment_pc(&mut self) {
        self.pc = (self.pc + 2) % 0x1000;
    }

    fn set_index_reg(&mut self, value: u16) {
        assert!(value <= 0xFFF);
        self.index = value;
    }

    const fn increment_index_reg_by(&mut self, value: u16) -> bool {
        self.index = self.index.wrapping_add(value);
        self.index > 0xFFF
    }

    fn v_reg_up_to(&self, inc: usize) -> Box<[u8]> {
        assert!(inc <= 0xF);
        self.v[0..=inc].to_vec().into_boxed_slice()
    }

    fn set_v_reg_range(&mut self, reg: u8, vals: &[u8]) {
        let reg = reg as usize;
        assert!(reg + vals.len() - 1 <= 0xF);
        self.v[reg..reg + vals.len()].copy_from_slice(vals);
    }

    // --- Instructions ---

    fn cls(&mut self) {
        self.gpu.clear_framebuffer();
    }

    fn ret(&mut self) {
        let new_addr = self.ram.pop_from_stack();
        self.set_pc(new_addr);
    }

    fn jp_addr(&mut self, addr: u16) {
        self.set_pc(addr);
    }

    const fn call_addr(&mut self, addr: u16) {
        self.ram.push_to_stack(self.pc);
        self.pc = addr;
    }

    const fn se_vx_byte(&mut self, x: u8, kk: u8) {
        if self.v[x as usize] == kk {
            self.increment_pc();
        }
    }

    const fn sne_vx_byte(&mut self, x: u8, kk: u8) {
        if self.v[x as usize] != kk {
            self.increment_pc();
        }
    }

    const fn se_vx_vy(&mut self, x: u8, y: u8) {
        if self.v[x as usize] == self.v[y as usize] {
            self.increment_pc();
        }
    }

    const fn ld_vx_byte(&mut self, x: u8, kk: u8) {
        self.v[x as usize] = kk;
    }

    const fn add_vx_byte(&mut self, x: u8, kk: u8) {
        self.v[x as usize] = self.v[x as usize].wrapping_add(kk);
    }

    const fn ld_vx_vy(&mut self, x: u8, y: u8) {
        self.v[x as usize] = self.v[y as usize];
    }

    const fn or_vx_vy(&mut self, x: u8, y: u8) {
        self.v[x as usize] |= self.v[y as usize];

        if self.cpu_config.reset_flag_for_bitwise_operations {
            self.v[0xF] = 0;
        }
    }

    const fn and_vx_vy(&mut self, x: u8, y: u8) {
        self.v[x as usize] &= self.v[y as usize];

        if self.cpu_config.reset_flag_for_bitwise_operations {
            self.v[0xF] = 0;
        }
    }

    const fn xor_vx_vy(&mut self, x: u8, y: u8) {
        self.v[x as usize] ^= self.v[y as usize];

        if self.cpu_config.reset_flag_for_bitwise_operations {
            self.v[0xF] = 0;
        }
    }

    fn add_vx_vy(&mut self, x: u8, y: u8) {
        let (val, wrapped) = self.v[x as usize].overflowing_add(self.v[y as usize]);
        self.v[x as usize] = val;
        self.v[0xF] = u8::from(wrapped);
    }

    fn sub_vx_vy(&mut self, x: u8, y: u8) {
        let (val, wrapped) = self.v[x as usize].overflowing_sub(self.v[y as usize]);
        self.v[x as usize] = val;
        self.v[0xF] = u8::from(!wrapped);
    }

    const fn shr_vx(&mut self, x: u8, y: u8) {
        let v_used = if self.cpu_config.use_new_shift_instruction {
            self.v[x as usize]
        } else {
            self.v[y as usize]
        };

        self.v[x as usize] = v_used >> 1;
        self.v[0xF] = v_used & 1;
    }

    fn subn_vx_vy(&mut self, x: u8, y: u8) {
        let (val, wrapped) = self.v[y as usize].overflowing_sub(self.v[x as usize]);
        self.v[x as usize] = val;
        self.v[0xF] = u8::from(!wrapped);
    }

    const fn shl_vx(&mut self, x: u8, y: u8) {
        let v_used = if self.cpu_config.use_new_shift_instruction {
            self.v[x as usize]
        } else {
            self.v[y as usize]
        };

        self.v[x as usize] = v_used << 1;
        self.v[0xF] = (v_used & 0x80) >> 7;
    }

    const fn sne_vx_vy(&mut self, x: u8, y: u8) {
        if self.v[x as usize] != self.v[y as usize] {
            self.increment_pc();
        }
    }

    fn ld_i_addr(&mut self, addr: u16) {
        self.set_index_reg(addr);
    }

    fn jp_v0_addr(&mut self, x: u8, addr: u16) {
        self.set_pc(if self.cpu_config.use_new_jump_instruction {
            u16::from(self.v[x as usize]) + addr
        } else {
            u16::from(self.v[0]) + addr
        });
    }

    fn rnd_vx_byte(&mut self, x: u8, kk: u8) {
        self.v[x as usize] = kk & fastrand::u8(..);
    }

    fn drw_vx_vy_nibble(&mut self, x: u8, y: u8, n: u8) {
        let sprite = self.ram.read_bytes(self.index, u16::from(n));
        self.v[0xF] = u8::from(self.gpu.draw_sprite(
            &sprite,
            self.v[x as usize],
            self.v[y as usize],
        ));
    }

    const fn skp_vx(&mut self, x: u8) {
        if self.key_states[self.v[x as usize] as usize] {
            self.increment_pc();
        }
    }

    const fn sknp_vx(&mut self, x: u8) {
        if !self.key_states[self.v[x as usize] as usize] {
            self.increment_pc();
        }
    }

    fn ld_vx_dt(&mut self, x: u8) {
        self.v[x as usize] = *self.delay_timer;
    }

    const fn ld_vx_k(&mut self, x: u8) {
        self.next_press_state = NextPressState::Receiving;
        self.x_for_next = x;
    }

    fn ld_dt_vx(&mut self, x: u8) {
        *self.delay_timer = self.v[x as usize];
    }

    fn ld_st_vx(&mut self, x: u8) {
        *self.sound_timer = self.v[x as usize];
    }

    fn add_i_vx(&mut self, x: u8) {
        let index_out_of_range = self.increment_index_reg_by(u16::from(self.v[x as usize]));

        if index_out_of_range && self.cpu_config.set_flag_for_index_overflow {
            self.v[0xF] = 1;
        }
    }

    fn ld_f_vx(&mut self, x: u8) {
        self.set_index_reg(self.ram.hex_digit_address(self.v[x as usize]));
    }

    fn ld_b_vx(&mut self, x: u8) {
        let vx = self.v[x as usize];
        let bcd = [vx / 100, (vx / 10) % 10, vx % 10];
        self.ram.write_bytes(&bcd, self.index);
    }

    fn ld_i_vx(&mut self, x: u8) {
        self.ram
            .write_bytes(&self.v_reg_up_to(x as usize), self.index);

        if self.cpu_config.move_index_with_reads {
            self.increment_index_reg_by(u16::from(x) + 1);
        }
    }

    fn ld_vx_i(&mut self, x: u8) {
        let bytes = self.ram.read_bytes(self.index, u16::from(x) + 1);

        self.set_v_reg_range(0, &bytes);

        if self.cpu_config.move_index_with_reads {
            self.increment_index_reg_by(u16::from(x) + 1);
        }
    }
}
