use crate::{
    config::CpuConfig,
    gpu::Gpu,
    input::InputManager,
    ram::{self, Ram},
    timer::Timer,
};
use alloc::boxed::Box;
use anyhow::{Result, bail};
use derive_more::{Deref, DerefMut};

#[derive(Clone, Copy, Debug, Deref, DerefMut, Eq, Hash, PartialEq)]
pub struct Opcode(u16);

impl Opcode {
    pub fn from_u8s(high: u8, low: u8) -> Self {
        Self((u16::from(high) << 8) | u16::from(low))
    }

    pub fn addr(self) -> u16 {
        *self & 0x0FFF
    }

    pub fn kk(self) -> u8 {
        (*self & 0x00FF) as u8
    }

    pub fn s(self) -> u8 {
        ((*self & 0xF000) >> 12) as u8
    }

    pub fn x(self) -> u8 {
        ((*self & 0x0F00) >> 8) as u8
    }

    pub fn x_usize(self) -> usize {
        self.x() as usize
    }

    pub fn y(self) -> u8 {
        ((*self & 0x00F0) >> 4) as u8
    }

    pub fn y_usize(self) -> usize {
        self.y() as usize
    }

    pub fn x_and_y_usize(self) -> (usize, usize) {
        (self.x_usize(), self.y_usize())
    }

    pub fn n(self) -> u8 {
        (*self & 0x000F) as u8
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Instr {
    Cls,
    Ret,
    JpAddr,
    CallAddr,
    SeVxByte,
    SneVxByte,
    SeVxVy,
    LdVxByte,
    AddVxByte,
    LdVxVy,
    OrVxVy,
    AndVxVy,
    XorVxVy,
    AddVxVy,
    SubVxVy,
    ShrVx,
    SubnVxVy,
    ShlVx,
    SneVxVy,
    LdIAddr,
    JpV0Addr,
    RndVxByte,
    DrwVxVyNibble,
    SkpVx,
    SknpVx,
    LdVxDt,
    LdVxK,
    LdDtVx,
    LdStVx,
    AddIVx,
    LdFVx,
    LdBVx,
    LdIVx,
    LdVxI,
}

impl Instr {
    pub fn from_op(op: Opcode) -> Result<Self> {
        macro_rules! invalid {
            () => {
                bail!("Invalid instruction called.")
            };
        }

        match op.s() {
            0x0 => match op.addr() {
                0x0E0 => Ok(Self::Cls),
                0x0EE => Ok(Self::Ret),
                _ => bail!("Machine code routines are not supported."),
            },

            0x1 => Ok(Self::JpAddr),
            0x2 => Ok(Self::CallAddr),
            0x3 => Ok(Self::SeVxByte),
            0x4 => Ok(Self::SneVxByte),

            0x5 => {
                if op.n() == 0x0 {
                    Ok(Self::SeVxVy)
                } else {
                    invalid!()
                }
            }

            0x6 => Ok(Self::LdVxByte),
            0x7 => Ok(Self::AddVxByte),

            0x8 => match op.n() {
                0x0 => Ok(Self::LdVxVy),
                0x1 => Ok(Self::OrVxVy),
                0x2 => Ok(Self::AndVxVy),
                0x3 => Ok(Self::XorVxVy),
                0x4 => Ok(Self::AddVxVy),
                0x5 => Ok(Self::SubVxVy),
                0x6 => Ok(Self::ShrVx),
                0x7 => Ok(Self::SubnVxVy),
                0xE => Ok(Self::ShlVx),
                _ => invalid!(),
            },

            0x9 => {
                if op.n() == 0x0 {
                    Ok(Self::SneVxVy)
                } else {
                    invalid!()
                }
            }

            0xA => Ok(Self::LdIAddr),
            0xB => Ok(Self::JpV0Addr),
            0xC => Ok(Self::RndVxByte),
            0xD => Ok(Self::DrwVxVyNibble),

            0xE => match op.kk() {
                0x9E => Ok(Self::SkpVx),
                0xA1 => Ok(Self::SknpVx),
                _ => invalid!(),
            },

            0xF => match op.kk() {
                0x07 => Ok(Self::LdVxDt),
                0x0A => Ok(Self::LdVxK),
                0x15 => Ok(Self::LdDtVx),
                0x18 => Ok(Self::LdStVx),
                0x1E => Ok(Self::AddIVx),
                0x29 => Ok(Self::LdFVx),
                0x33 => Ok(Self::LdBVx),
                0x55 => Ok(Self::LdIVx),
                0x65 => Ok(Self::LdVxI),
                _ => invalid!(),
            },

            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Eq, Hash, PartialEq)]
pub struct CpuRefs<'a> {
    pub ram: &'a mut Ram,
    pub gpu: &'a mut Gpu,
    pub input_manager: &'a mut InputManager,
    pub delay_timer: &'a mut Timer,
    pub sound_timer: &'a mut Timer,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cpu {
    pub config: CpuConfig,
    pc: u16,
    index: u16,
    v: [u8; 16],
}

impl Cpu {
    pub fn new(config: CpuConfig) -> Result<Self> {
        if config.instructions_per_second <= 0.0 {
            bail!("The Cpu's instruction-per-second rate must be greater than 0.");
        }

        if !config.use_true_randomness {
            fastrand::seed(config.fake_randomness_seed);
        }

        Ok(Self {
            config,
            pc: ram::PROGRAM_ADDRESS,
            index: 0,
            v: [0; 16],
        })
    }

    pub fn tick(&mut self, r: &mut CpuRefs) -> Result<()> {
        let op = self.fetch(r.ram);
        let instr = Instr::from_op(op)?;
        self.execute(instr, op, r);
        Ok(())
    }

    fn fetch(&mut self, ram: &Ram) -> Opcode {
        let instruction_bytes = ram.read_bytes(self.pc, 2);
        self.pc = (self.pc + 2) % 0x1000;
        Opcode::from_u8s(instruction_bytes[0], instruction_bytes[1])
    }

    fn execute(&mut self, instr: Instr, op: Opcode, r: &mut CpuRefs) {
        match instr {
            Instr::Cls => Self::cls(r),
            Instr::Ret => self.ret(r),
            Instr::JpAddr => self.jp_addr(op),
            Instr::CallAddr => self.call_addr(op, r),
            Instr::SeVxByte => self.se_vx_byte(op),
            Instr::SneVxByte => self.sne_vx_byte(op),
            Instr::SeVxVy => self.se_vx_vy(op),
            Instr::LdVxByte => self.ld_vx_byte(op),
            Instr::AddVxByte => self.add_vx_byte(op),
            Instr::LdVxVy => self.ld_vx_vy(op),
            Instr::OrVxVy => self.or_vx_vy(op),
            Instr::AndVxVy => self.and_vx_vy(op),
            Instr::XorVxVy => self.xor_vx_vy(op),
            Instr::AddVxVy => self.add_vx_vy(op),
            Instr::SubVxVy => self.sub_vx_vy(op),
            Instr::ShrVx => self.shr_vx(op),
            Instr::SubnVxVy => self.subn_vx_vy(op),
            Instr::ShlVx => self.shl_vx(op),
            Instr::SneVxVy => self.sne_vx_vy(op),
            Instr::LdIAddr => self.ld_i_addr(op),
            Instr::JpV0Addr => self.jp_v0_addr(op),
            Instr::RndVxByte => self.rnd_vx_byte(op),
            Instr::DrwVxVyNibble => self.drw_vx_vy_nibble(op, r),
            Instr::SkpVx => self.skp_vx(op, r),
            Instr::SknpVx => self.sknp_vx(op, r),
            Instr::LdVxDt => self.ld_vx_dt(op, r),
            Instr::LdVxK => self.ld_vx_k(op, r),
            Instr::LdDtVx => self.ld_dt_vx(op, r),
            Instr::LdStVx => self.ld_st_vx(op, r),
            Instr::AddIVx => self.add_i_vx(op),
            Instr::LdFVx => self.ld_f_vx(op, r),
            Instr::LdBVx => self.ld_b_vx(op, r),
            Instr::LdIVx => self.ld_i_vx(op, r),
            Instr::LdVxI => self.ld_vx_i(op, r),
        }
    }

    pub fn set_pc(&mut self, value: u16) {
        assert!(value <= 0xFFF);
        self.pc = value;
    }

    pub const fn increment_pc(&mut self) {
        self.pc = (self.pc + 2) % 0x1000;
    }

    pub fn set_index_reg(&mut self, value: u16) {
        assert!(value <= 0xFFF);
        self.index = value;
    }

    pub const fn increment_index_reg_by(&mut self, value: u16) -> bool {
        self.index = self.index.wrapping_add(value);
        self.index > 0xFFF
    }

    pub const fn v_reg(&self, reg: u8) -> u8 {
        self.v[reg as usize]
    }

    pub fn v_reg_xy(&self, x: u8, y: u8) -> (u8, u8) {
        assert!(x <= 0xF && y <= 0xF);
        (self.v[x as usize], self.v[y as usize])
    }

    pub fn v_reg_up_to(&self, inc: usize) -> Box<[u8]> {
        assert!(inc <= 0xF);
        self.v[0..=inc].to_vec().into_boxed_slice()
    }

    pub const fn set_v_reg(&mut self, reg: u8, val: u8) {
        self.v[reg as usize] = val;
    }

    pub fn set_v_reg_range(&mut self, reg: u8, vals: &[u8]) {
        let reg = reg as usize;
        assert!(reg + vals.len() - 1 <= 0xF);
        self.v[reg..reg + vals.len()].copy_from_slice(vals);
    }

    fn cls(r: &mut CpuRefs) {
        r.gpu.clear_framebuffer();
    }

    fn ret(&mut self, r: &mut CpuRefs) {
        let new_addr = r.ram.pop_from_stack();
        self.set_pc(new_addr);
    }

    fn jp_addr(&mut self, op: Opcode) {
        self.set_pc(op.addr());
    }

    fn call_addr(&mut self, op: Opcode, r: &mut CpuRefs) {
        r.ram.push_to_stack(self.pc);
        self.pc = op.addr();
    }

    fn se_vx_byte(&mut self, op: Opcode) {
        if self.v_reg(op.x()) == op.kk() {
            self.increment_pc();
        }
    }

    fn sne_vx_byte(&mut self, op: Opcode) {
        if self.v_reg(op.x()) != op.kk() {
            self.increment_pc();
        }
    }

    fn se_vx_vy(&mut self, op: Opcode) {
        let (vx, vy) = self.v_reg_xy(op.x(), op.y());

        if vx == vy {
            self.increment_pc();
        }
    }

    fn ld_vx_byte(&mut self, op: Opcode) {
        self.set_v_reg(op.x(), op.kk());
    }

    fn add_vx_byte(&mut self, op: Opcode) {
        let x = op.x_usize();
        self.v[x] = self.v[x].wrapping_add(op.kk());
    }

    fn ld_vx_vy(&mut self, op: Opcode) {
        self.v[op.x_usize()] = self.v[op.y_usize()];
    }

    fn or_vx_vy(&mut self, op: Opcode) {
        self.v[op.x_usize()] |= self.v[op.y_usize()];

        if self.config.reset_flag_for_bitwise_operations {
            self.v[0xF] = 0;
        }
    }

    fn and_vx_vy(&mut self, op: Opcode) {
        self.v[op.x_usize()] &= self.v[op.y_usize()];

        if self.config.reset_flag_for_bitwise_operations {
            self.v[0xF] = 0;
        }
    }

    fn xor_vx_vy(&mut self, op: Opcode) {
        self.v[op.x_usize()] ^= self.v[op.y_usize()];

        if self.config.reset_flag_for_bitwise_operations {
            self.v[0xF] = 0;
        }
    }

    fn add_vx_vy(&mut self, op: Opcode) {
        let (x, y) = op.x_and_y_usize();
        let (val, wrapped) = self.v[x].overflowing_add(self.v[y]);
        self.v[x] = val;
        self.v[0xF] = u8::from(wrapped);
    }

    fn sub_vx_vy(&mut self, op: Opcode) {
        let (x, y) = (op.x_usize(), op.y_usize());
        let (val, wrapped) = self.v[x].overflowing_sub(self.v[y]);
        self.v[x] = val;
        self.v[0xF] = u8::from(!wrapped);
    }

    fn shr_vx(&mut self, op: Opcode) {
        let (x, y) = (op.x_usize(), op.y_usize());

        let v_used = if self.config.use_new_shift_instruction {
            self.v[x]
        } else {
            self.v[y]
        };

        self.v[x] = v_used >> 1;
        self.v[0xF] = v_used & 1;
    }

    fn subn_vx_vy(&mut self, op: Opcode) {
        let (x, y) = (op.x_usize(), op.y_usize());
        let (val, wrapped) = self.v[y].overflowing_sub(self.v[x]);
        self.v[x] = val;
        self.v[0xF] = u8::from(!wrapped);
    }

    fn shl_vx(&mut self, op: Opcode) {
        let (x, y) = (op.x_usize(), op.y_usize());

        let v_used = if self.config.use_new_shift_instruction {
            self.v[x]
        } else {
            self.v[y]
        };

        self.v[x] = v_used << 1;
        self.v[0xF] = (v_used & 0x80) >> 7;
    }

    fn sne_vx_vy(&mut self, op: Opcode) {
        let (x, y) = (op.x_usize(), op.y_usize());

        if self.v[x] != self.v[y] {
            self.increment_pc();
        }
    }

    fn ld_i_addr(&mut self, op: Opcode) {
        self.set_index_reg(op.addr());
    }

    fn jp_v0_addr(&mut self, op: Opcode) {
        self.set_pc(if self.config.use_new_jump_instruction {
            u16::from(self.v_reg(op.x())) + op.addr()
        } else {
            u16::from(self.v_reg(0)) + op.addr()
        });
    }

    fn rnd_vx_byte(&mut self, op: Opcode) {
        self.set_v_reg(op.x(), op.kk() & fastrand::u8(..));
    }

    fn drw_vx_vy_nibble(&mut self, op: Opcode, r: &mut CpuRefs) {
        let sprite = r.ram.read_bytes(self.index, u16::from(op.n()));

        let (x, y) = op.x_and_y_usize();
        self.v[0xF] = u8::from(r.gpu.draw_sprite(&sprite, self.v[x], self.v[y]));
    }

    fn skp_vx(&mut self, op: Opcode, r: &mut CpuRefs) {
        if r.input_manager.key(self.v_reg(op.x())) {
            self.increment_pc();
        }
    }

    fn sknp_vx(&mut self, op: Opcode, r: &mut CpuRefs) {
        if !r.input_manager.key(self.v_reg(op.x())) {
            self.increment_pc();
        }
    }

    fn ld_vx_dt(&mut self, op: Opcode, r: &mut CpuRefs) {
        self.set_v_reg(op.x(), **r.delay_timer);
    }

    fn ld_vx_k(&mut self, op: Opcode, r: &mut CpuRefs) {
        self.set_v_reg(op.x(), r.input_manager.next_key_press());
    }

    fn ld_dt_vx(&self, op: Opcode, r: &mut CpuRefs) {
        **r.delay_timer = self.v_reg(op.x());
    }

    fn ld_st_vx(&self, op: Opcode, r: &mut CpuRefs) {
        **r.sound_timer = self.v_reg(op.x());
    }

    fn add_i_vx(&mut self, op: Opcode) {
        let index_out_of_range = self.increment_index_reg_by(u16::from(self.v[op.x_usize()]));

        if index_out_of_range && self.config.set_flag_for_index_overflow {
            self.v[0xF] = 1;
        }
    }

    fn ld_f_vx(&mut self, op: Opcode, r: &mut CpuRefs) {
        self.set_index_reg(r.ram.hex_digit_address(self.v_reg(op.x())));
    }

    fn ld_b_vx(&self, op: Opcode, r: &mut CpuRefs) {
        let vx = self.v_reg(op.x());
        let bcd = [vx / 100, (vx / 10) % 10, vx % 10];
        r.ram.write_bytes(&bcd, self.index);
    }

    fn ld_i_vx(&mut self, op: Opcode, r: &mut CpuRefs) {
        let x = op.x();

        r.ram.write_bytes(&self.v_reg_up_to(x as usize), self.index);

        if self.config.move_index_with_reads {
            self.increment_index_reg_by(u16::from(x) + 1);
        }
    }

    fn ld_vx_i(&mut self, op: Opcode, r: &mut CpuRefs) {
        let x = op.x();

        let bytes = r.ram.read_bytes(self.index, u16::from(x) + 1);

        self.set_v_reg_range(0, &bytes);

        if self.config.move_index_with_reads {
            self.increment_index_reg_by(u16::from(x) + 1);
        }
    }
}
