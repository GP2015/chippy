use derive_more::{Deref, DerefMut};

#[derive(Clone, Copy, Debug, Deref, DerefMut, Eq, Hash, PartialEq)]
pub struct Timer(pub u8);

impl Timer {
    pub const fn new() -> Self {
        Self(0)
    }

    pub const fn tick(&mut self) {
        self.0 = self.0.saturating_sub(1);
    }
}
