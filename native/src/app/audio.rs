use crate::cfg::{AudioConfig, ToneWaveform};
use anyhow::{Result, bail};
use rodio::{
    DeviceSinkBuilder, MixerDeviceSink, Player,
    source::{SawtoothWave, SineWave, SquareWave, TriangleWave},
};

pub struct AudioEngine {
    _handle: MixerDeviceSink,
    player: Player,
}

impl AudioEngine {
    pub fn new(cfg: AudioConfig) -> Result<Self> {
        let mut handle = match DeviceSinkBuilder::open_default_sink() {
            Ok(s) => s,
            Err(e) => {
                bail!("Failed to open audio stream ({e}).");
            }
        };

        handle.log_on_drop(false);

        let player = Player::connect_new(handle.mixer());
        player.pause();

        match cfg.tone_waveform {
            ToneWaveform::Sine => player.append(SineWave::new(cfg.tone_frequency)),
            ToneWaveform::Square => player.append(SquareWave::new(cfg.tone_frequency)),
            ToneWaveform::Triangle => player.append(TriangleWave::new(cfg.tone_frequency)),
            ToneWaveform::Sawtooth => player.append(SawtoothWave::new(cfg.tone_frequency)),
        }

        Ok(Self {
            _handle: handle,
            player,
        })
    }

    pub fn play(&self) {
        self.player.play();
    }

    pub fn pause(&self) {
        self.player.pause();
    }
}
