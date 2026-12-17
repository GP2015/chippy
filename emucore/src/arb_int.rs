use derive_more::Deref;

#[derive(Clone, Copy, Debug, Default, Deref, Eq, Hash, PartialEq)]
pub struct U4(u8);

impl U4 {
    #[must_use]
    pub const fn new(v: u8) -> Option<Self> {
        if v <= 0xF { Some(Self(v)) } else { None }
    }
}

#[derive(Clone, Copy, Debug, Deref, Eq, Hash, PartialEq)]
pub struct U12(u16);

impl U12 {
    #[must_use]
    pub const fn new(v: u16) -> Option<Self> {
        if v <= 0xFFF { Some(Self(v)) } else { None }
    }
}
