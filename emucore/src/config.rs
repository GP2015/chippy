use anyhow::{Result, anyhow};
use serde::Deserialize;
use serde_with::serde_as;

#[serde_as]
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Config {
    pub cpu: CpuConfig,
    pub gpu: GPUConfig,
    pub ram: RamConfig,
    pub sound_timer: SoundTimerConfig,
}

impl Config {
    pub fn new(raw: &str) -> Result<Self> {
        toml::from_str(raw).map_err(|err| anyhow!("Could not parse config.toml ({err})."))
    }
}

#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct CpuConfig {
    pub instructions_per_second: f64,
    pub reset_flag_for_bitwise_operations: bool,
    pub use_new_shift_instruction: bool,
    pub use_new_jump_instruction: bool,
    pub set_flag_for_index_overflow: bool,
    pub move_index_with_reads: bool,
    pub limit_to_one_draw_per_frame: bool,
    pub use_true_randomness: bool,
    pub fake_randomness_seed: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq)]
pub struct GPUConfig {
    pub pixel_color_when_active: u32,
    pub pixel_color_when_inactive: u32,
    pub screen_border_color: u32,
    pub horizontal_resolution: u32,
    pub vertical_resolution: u32,
    pub wrap_sprite_positions: bool,
    pub wrap_sprite_pixels: bool,
}

#[serde_as]
#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq)]
pub struct RamConfig {
    pub font_starting_address: u16,
    #[serde_as(as = "[_; 80]")]
    pub font_data: [u8; 80],
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ToneWaveform {
    Sine,
    Square,
    Triangle,
    Sawtooth,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct SoundTimerConfig {
    pub tone_frequency: f32,
    pub tone_waveform: ToneWaveform,
}
