use crate::{FRAMEBUFFER_SIZE, HOR_RES, VER_RES, cfg::GpuConfig};

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Gpu {
    cfg: GpuConfig,
    framebuffer: [bool; FRAMEBUFFER_SIZE],
}

impl Gpu {
    pub const fn new(cfg: GpuConfig) -> Self {
        Self {
            cfg,
            framebuffer: [false; FRAMEBUFFER_SIZE],
        }
    }

    pub const fn framebuffer(&self) -> &[bool; FRAMEBUFFER_SIZE] {
        &self.framebuffer
    }

    pub fn clear_framebuffer(&mut self) {
        self.framebuffer.fill(false);
    }

    pub fn draw_sprite(&mut self, sprite: &[u8], x_pos: u8, y_pos: u8) -> bool {
        let mut x_pos = u32::from(x_pos);
        let mut y_pos = u32::from(y_pos);

        if self.cfg.wrap_sprite_positions {
            x_pos %= HOR_RES;
            y_pos %= VER_RES;
        } else if x_pos >= HOR_RES || y_pos >= VER_RES {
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

    const fn draw_pixel(&mut self, mut x_pos: u32, mut y_pos: u32) -> Option<bool> {
        let width = HOR_RES;
        let height = VER_RES;

        if self.cfg.wrap_sprite_pixels {
            x_pos %= width;
            y_pos %= height;
        } else if x_pos >= width || y_pos >= height {
            return None;
        }

        let index = (y_pos * width + x_pos) as usize;

        let collision = self.framebuffer[index];
        self.framebuffer[index] ^= true;
        Some(collision)
    }
}
