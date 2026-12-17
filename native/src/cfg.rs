use alloc::{string::String, vec::Vec};
use anyhow::{Result, anyhow};
use emucore::Config as CoreConfig;
use serde::Deserialize;
use serde_with::serde_as;
use std::fs;
use winit::keyboard::{Key, SmolStr};

const CFG_PATH: &str = "config.toml";

fn deserialize_keys<'de, D>(deserializer: D) -> Result<[Key<SmolStr>; 16], D::Error>
where
    D: serde::Deserializer<'de>,
{
    Vec::<String>::deserialize(deserializer)?
        .into_iter()
        .map(|key| Key::Character(SmolStr::new(key)))
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| serde::de::Error::custom("expected exactly 16 keys"))
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ToneWaveform {
    Sine,
    Square,
    Triangle,
    Sawtooth,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct AudioConfig {
    pub tone_frequency: f32,
    pub tone_waveform: ToneWaveform,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct RuntimeConfig {
    #[serde(deserialize_with = "deserialize_keys")]
    pub key_bindings: [Key<SmolStr>; 16],
    pub instructions_per_second: f64,
    pub pixel_color_when_active: u32,
    pub pixel_color_when_inactive: u32,
    pub screen_border_color: u32,
    pub audio: AudioConfig,
}

#[serde_as]
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Config {
    pub runtime: RuntimeConfig,
    pub core: CoreConfig,
}

impl Config {
    pub fn parse() -> Result<Self> {
        let raw_config = fs::read_to_string(CFG_PATH)
            .map_err(|e| anyhow!("Failed to read config file at {CFG_PATH}: {e}"))?;
        toml::from_str(&raw_config).map_err(|e| anyhow!("Failed to parse config file: {e}."))
    }
}
