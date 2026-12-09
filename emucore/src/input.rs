#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct InputManager {
    key_states: [bool; 16],
    newest_key: u8,
}

impl InputManager {
    pub const fn new() -> Self {
        Self {
            key_states: [false; 16],
            newest_key: 0,
        }
    }

    pub const fn set_key(&mut self, idx: u8, down: bool) {
        self.key_states[idx as usize] = down;

        if down {
            self.newest_key = idx;
        }
    }

    pub const fn key(&self, idx: u8) -> bool {
        self.key_states[idx as usize]
    }

    pub fn next_key_press(&self) -> u8 {
        todo!()
    }
}
