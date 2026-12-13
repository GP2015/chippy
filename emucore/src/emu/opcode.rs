use derive_more::Deref;

#[derive(Clone, Copy, Debug, Deref, Eq, Hash, PartialEq)]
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

    pub fn y(self) -> u8 {
        ((*self & 0x00F0) >> 4) as u8
    }

    pub fn n(self) -> u8 {
        (*self & 0x000F) as u8
    }
}
