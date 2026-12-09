use crate::config::GPUConfig;
use alloc::{boxed::Box, vec};

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Gpu {
    config: GPUConfig,
    framebuffer: Box<[bool]>,
}

impl Gpu {
    pub fn new(config: GPUConfig) -> Self {
        let framebuffer_size = config.horizontal_resolution * config.vertical_resolution;

        Self {
            config,
            framebuffer: vec![false; framebuffer_size as usize].into_boxed_slice(),
        }
    }

    pub const fn resolution(&self) -> (u32, u32) {
        (
            self.config.horizontal_resolution,
            self.config.vertical_resolution,
        )
    }

    pub const fn active_color(&self) -> u32 {
        self.config.pixel_color_when_active
    }

    pub const fn inactive_color(&self) -> u32 {
        self.config.pixel_color_when_inactive
    }

    pub const fn border_color(&self) -> u32 {
        self.config.screen_border_color
    }

    pub fn framebuffer(&self) -> &[bool] {
        &self.framebuffer
    }

    pub fn clear_framebuffer(&mut self) {
        self.framebuffer.fill(false);
    }

    pub fn draw_sprite(&mut self, sprite: &[u8], x_pos: u8, y_pos: u8) -> bool {
        assert!(sprite.len() < 16);

        let mut x_pos = u32::from(x_pos);
        let mut y_pos = u32::from(y_pos);

        if self.config.wrap_sprite_positions {
            x_pos %= self.config.horizontal_resolution;
            y_pos %= self.config.vertical_resolution;
        } else if x_pos >= self.config.horizontal_resolution
            || y_pos >= self.config.vertical_resolution
        {
            return false;
        }

        let mut collided = false;

        for (i, &pix) in sprite.iter().enumerate() {
            #[allow(clippy::cast_possible_truncation)]
            if self.draw_byte(pix, x_pos, y_pos + i as u32) {
                collided = true;
            }
        }

        collided
    }

    fn draw_byte(&mut self, mut byte: u8, x_pos: u32, y_pos: u32) -> bool {
        let mut collided = false;

        for i in (0..8).rev() {
            let should_draw_bit = byte & 0x01 == 1;
            byte >>= 1;

            if !should_draw_bit {
                continue;
            }

            if self.draw_pixel(x_pos + i, y_pos) == Some(true) {
                collided = true;
            }
        }

        collided
    }

    fn draw_pixel(&mut self, mut x_pos: u32, mut y_pos: u32) -> Option<bool> {
        let width = self.config.horizontal_resolution;
        let height = self.config.vertical_resolution;

        if self.config.wrap_sprite_pixels {
            x_pos %= width;
            y_pos %= height;
        } else if x_pos >= width || y_pos >= height {
            return None;
        }

        let index = y_pos * width + x_pos;

        let collision = self.framebuffer[index as usize];
        self.framebuffer[index as usize] ^= true;
        Some(collision)
    }
}
