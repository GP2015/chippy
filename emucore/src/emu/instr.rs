use crate::emu::opcode::Opcode;
use anyhow::{Result, bail};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Instr {
    Cls,
    Ret,
    JpAddr(u16),
    CallAddr(u16),
    SeVxByte(u8, u8),
    SneVxByte(u8, u8),
    SeVxVy(u8, u8),
    LdVxByte(u8, u8),
    AddVxByte(u8, u8),
    LdVxVy(u8, u8),
    OrVxVy(u8, u8),
    AndVxVy(u8, u8),
    XorVxVy(u8, u8),
    AddVxVy(u8, u8),
    SubVxVy(u8, u8),
    ShrVx(u8, u8),
    SubnVxVy(u8, u8),
    ShlVx(u8, u8),
    SneVxVy(u8, u8),
    LdIAddr(u16),
    JpV0Addr(u8, u16),
    RndVxByte(u8, u8),
    DrwVxVyNibble(u8, u8, u8),
    SkpVx(u8),
    SknpVx(u8),
    LdVxDt(u8),
    LdVxK(u8),
    LdDtVx(u8),
    LdStVx(u8),
    AddIVx(u8),
    LdFVx(u8),
    LdBVx(u8),
    LdIVx(u8),
    LdVxI(u8),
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

            0x1 => Ok(Self::JpAddr(op.addr())),
            0x2 => Ok(Self::CallAddr(op.addr())),
            0x3 => Ok(Self::SeVxByte(op.x(), op.kk())),
            0x4 => Ok(Self::SneVxByte(op.x(), op.kk())),

            0x5 => {
                if op.n() == 0x0 {
                    Ok(Self::SeVxVy(op.x(), op.y()))
                } else {
                    invalid!()
                }
            }

            0x6 => Ok(Self::LdVxByte(op.x(), op.kk())),
            0x7 => Ok(Self::AddVxByte(op.x(), op.kk())),

            0x8 => match op.n() {
                0x0 => Ok(Self::LdVxVy(op.x(), op.y())),
                0x1 => Ok(Self::OrVxVy(op.x(), op.y())),
                0x2 => Ok(Self::AndVxVy(op.x(), op.y())),
                0x3 => Ok(Self::XorVxVy(op.x(), op.y())),
                0x4 => Ok(Self::AddVxVy(op.x(), op.y())),
                0x5 => Ok(Self::SubVxVy(op.x(), op.y())),
                0x6 => Ok(Self::ShrVx(op.x(), op.y())),
                0x7 => Ok(Self::SubnVxVy(op.x(), op.y())),
                0xE => Ok(Self::ShlVx(op.x(), op.y())),
                _ => invalid!(),
            },

            0x9 => {
                if op.n() == 0x0 {
                    Ok(Self::SneVxVy(op.x(), op.y()))
                } else {
                    invalid!()
                }
            }

            0xA => Ok(Self::LdIAddr(op.addr())),
            0xB => Ok(Self::JpV0Addr(op.x(), op.addr())),
            0xC => Ok(Self::RndVxByte(op.x(), op.kk())),
            0xD => Ok(Self::DrwVxVyNibble(op.x(), op.y(), op.n())),

            0xE => match op.kk() {
                0x9E => Ok(Self::SkpVx(op.x())),
                0xA1 => Ok(Self::SknpVx(op.x())),
                _ => invalid!(),
            },

            0xF => match op.kk() {
                0x07 => Ok(Self::LdVxDt(op.x())),
                0x0A => Ok(Self::LdVxK(op.x())),
                0x15 => Ok(Self::LdDtVx(op.x())),
                0x18 => Ok(Self::LdStVx(op.x())),
                0x1E => Ok(Self::AddIVx(op.x())),
                0x29 => Ok(Self::LdFVx(op.x())),
                0x33 => Ok(Self::LdBVx(op.x())),
                0x55 => Ok(Self::LdIVx(op.x())),
                0x65 => Ok(Self::LdVxI(op.x())),
                _ => invalid!(),
            },

            _ => unreachable!(),
        }
    }
}
