use serde::Deserialize;
use serde_with::serde_as;

#[serde_as]
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq)]
pub struct Config {
    pub cpu: CpuConfig,
    pub gpu: GpuConfig,
    pub ram: RamConfig,
}

#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq)]
pub struct CpuConfig {
    pub reset_flag_for_bitwise_operations: bool,
    pub use_new_shift_instruction: bool,
    pub use_new_jump_instruction: bool,
    pub set_flag_for_index_overflow: bool,
    pub move_index_with_reads: bool,
    pub use_true_randomness: bool,
    pub fake_randomness_seed: u64,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq)]
pub struct GpuConfig {
    pub horizontal_resolution: u32,
    pub vertical_resolution: u32,
    pub wrap_sprite_positions: bool,
    pub wrap_sprite_pixels: bool,
}

#[serde_as]
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq)]
pub struct RamConfig {
    pub font_starting_address: u16,
    #[serde_as(as = "[_; 80]")]
    pub font_data: [u8; 80],
}
