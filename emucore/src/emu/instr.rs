use crate::{
    arb_int::{U4, U12},
    emu::opcode::Opcode,
};
use log::warn;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Instr {
    Cls,
    Ret,
    JpAddr(U12),
    CallAddr(U12),
    SeVxByte(U4, u8),
    SneVxByte(U4, u8),
    SeVxVy(U4, U4),
    LdVxByte(U4, u8),
    AddVxByte(U4, u8),
    LdVxVy(U4, U4),
    OrVxVy(U4, U4),
    AndVxVy(U4, U4),
    XorVxVy(U4, U4),
    AddVxVy(U4, U4),
    SubVxVy(U4, U4),
    ShrVx(U4, U4),
    SubnVxVy(U4, U4),
    ShlVx(U4, U4),
    SneVxVy(U4, U4),
    LdIAddr(U12),
    JpV0Addr(U4, U12),
    RndVxByte(U4, u8),
    DrwVxVyNibble(U4, U4, U4),
    SkpVx(U4),
    SknpVx(U4),
    LdVxDt(U4),
    LdVxK(U4),
    LdDtVx(U4),
    LdStVx(U4),
    AddIVx(U4),
    LdFVx(U4),
    LdBVx(U4),
    LdIVx(U4),
    LdVxI(U4),
}

impl Instr {
    pub fn from_op(op: Opcode) -> Option<Self> {
        let invalid = || {
            warn!("Invalid instruction called.");
            None
        };

        match *op.s() {
            0x0 => match *op.addr() {
                0x0E0 => Some(Self::Cls),
                0x0EE => Some(Self::Ret),
                _ => {
                    warn!("Machine code routines are not supported.");
                    None
                }
            },

            0x1 => Some(Self::JpAddr(op.addr())),
            0x2 => Some(Self::CallAddr(op.addr())),
            0x3 => Some(Self::SeVxByte(op.x(), op.kk())),
            0x4 => Some(Self::SneVxByte(op.x(), op.kk())),

            0x5 => {
                if *op.n() == 0x0 {
                    Some(Self::SeVxVy(op.x(), op.y()))
                } else {
                    invalid()
                }
            }

            0x6 => Some(Self::LdVxByte(op.x(), op.kk())),
            0x7 => Some(Self::AddVxByte(op.x(), op.kk())),

            0x8 => match *op.n() {
                0x0 => Some(Self::LdVxVy(op.x(), op.y())),
                0x1 => Some(Self::OrVxVy(op.x(), op.y())),
                0x2 => Some(Self::AndVxVy(op.x(), op.y())),
                0x3 => Some(Self::XorVxVy(op.x(), op.y())),
                0x4 => Some(Self::AddVxVy(op.x(), op.y())),
                0x5 => Some(Self::SubVxVy(op.x(), op.y())),
                0x6 => Some(Self::ShrVx(op.x(), op.y())),
                0x7 => Some(Self::SubnVxVy(op.x(), op.y())),
                0xE => Some(Self::ShlVx(op.x(), op.y())),
                _ => invalid(),
            },

            0x9 => {
                if *op.n() == 0x0 {
                    Some(Self::SneVxVy(op.x(), op.y()))
                } else {
                    invalid()
                }
            }

            0xA => Some(Self::LdIAddr(op.addr())),
            0xB => Some(Self::JpV0Addr(op.x(), op.addr())),
            0xC => Some(Self::RndVxByte(op.x(), op.kk())),
            0xD => Some(Self::DrwVxVyNibble(op.x(), op.y(), op.n())),

            0xE => match op.kk() {
                0x9E => Some(Self::SkpVx(op.x())),
                0xA1 => Some(Self::SknpVx(op.x())),
                _ => invalid(),
            },

            0xF => match op.kk() {
                0x07 => Some(Self::LdVxDt(op.x())),
                0x0A => Some(Self::LdVxK(op.x())),
                0x15 => Some(Self::LdDtVx(op.x())),
                0x18 => Some(Self::LdStVx(op.x())),
                0x1E => Some(Self::AddIVx(op.x())),
                0x29 => Some(Self::LdFVx(op.x())),
                0x33 => Some(Self::LdBVx(op.x())),
                0x55 => Some(Self::LdIVx(op.x())),
                0x65 => Some(Self::LdVxI(op.x())),
                _ => invalid(),
            },

            _ => unreachable!(),
        }
    }
}
