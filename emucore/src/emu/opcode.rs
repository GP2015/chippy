use crate::arb_int::{U4, U12};
use derive_more::Deref;

#[derive(Clone, Copy, Debug, Deref, Eq, Hash, PartialEq)]
pub struct Opcode(u16);

impl Opcode {
    pub fn from_u8s(high: u8, low: u8) -> Self {
        Self((u16::from(high) << 8) | u16::from(low))
    }

    pub fn addr(self) -> U12 {
        U12::new(*self & 0x0FFF).expect("valid")
    }

    pub fn kk(self) -> u8 {
        (*self & 0x00FF) as u8
    }

    pub fn s(self) -> U4 {
        U4::new(((*self & 0xF000) >> 12) as u8).expect("valid")
    }

    pub fn x(self) -> U4 {
        U4::new(((*self & 0x0F00) >> 8) as u8).expect("valid")
    }

    pub fn y(self) -> U4 {
        U4::new(((*self & 0x00F0) >> 4) as u8).expect("valid")
    }

    pub fn n(self) -> U4 {
        U4::new((*self & 0x000F) as u8).expect("valid")
    }
}
