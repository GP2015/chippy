use alloc::rc::Rc;
use anyhow::{Result, anyhow};
use core::{cmp, num::NonZeroU32};
use emucore::{FRAMEBUFFER_SIZE, HOR_RES, VER_RES};
use softbuffer::{Buffer, Context, Surface};
use tracing::warn;
use winit::{
    dpi::PhysicalSize,
    event_loop::ActiveEventLoop,
    window::{Window, WindowButtons},
};

const WINDOW_TITLE: &str = "Chippy";
const BASE_RESOLUTION_SCALAR: u32 = 20;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Colours {
    pub border: u32,
    pub inactive: u32,
    pub active: u32,
}

#[derive(Debug)]
pub struct VisualEngine {
    window: Rc<Window>,
    _context: Context<Rc<Window>>,
    surface: Surface<Rc<Window>, Rc<Window>>,
    needs_resize: bool,
    col: Colours,
}

impl VisualEngine {
    pub fn new(event_loop: &ActiveEventLoop, colours: Colours) -> Result<Self> {
        let width = HOR_RES * BASE_RESOLUTION_SCALAR;
        let height = VER_RES * BASE_RESOLUTION_SCALAR;

        let attributes = Window::default_attributes()
            .with_inner_size(PhysicalSize::new(width, height))
            .with_title(WINDOW_TITLE)
            .with_enabled_buttons(WindowButtons::all());

        let window = Rc::new(
            event_loop
                .create_window(attributes)
                .map_err(|e| anyhow!("Failed to create window: {e}"))?,
        );

        let context = Context::new(window.clone())
            .map_err(|e| anyhow!("Failed to create graphics context: {e}"))?;

        let surface = Surface::new(&context, window.clone())
            .map_err(|e| anyhow!("Failed to create graphics surface: {e}"))?;

        let mut vis = Self {
            window,
            _context: context,
            surface,
            needs_resize: false,
            col: colours,
        };

        vis.set_surface_size(width, height);

        Ok(vis)
    }

    pub fn request_redraw(&self) {
        self.window.request_redraw();
    }

    pub fn render_buffer(&mut self) -> Option<Buffer<'_, Rc<Window>, Rc<Window>>> {
        self.surface
            .buffer_mut()
            .inspect_err(|e| {
                warn!("Failed to retrieve the render buffer: {e}");
            })
            .ok()
    }

    pub fn window_size(&self) -> (u32, u32) {
        let size = self.window.inner_size();
        (size.width, size.height)
    }

    pub fn set_surface_size(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            self.needs_resize = true;
            return;
        }

        if let Err(e) = self.surface.resize(
            NonZeroU32::new(width).expect("checked above"),
            NonZeroU32::new(height).expect("checked above"),
        ) {
            warn!("Failed to resize graphics surface: {e}");
            self.needs_resize = true;
            return;
        }

        self.needs_resize = false;
    }

    pub fn update_surface_size(&mut self) {
        if !self.needs_resize {
            return;
        }

        let window_size = self.window.inner_size();
        let width = window_size.width;
        let height = window_size.height;

        self.set_surface_size(width, height);
    }

    pub fn render(&mut self, framebuffer: &[bool; FRAMEBUFFER_SIZE]) {
        let (window_width, window_height) = self.window_size();

        let border_col = self.col.border;
        let inactive_col = self.col.inactive;
        let active_col = self.col.active;

        let Some(mut render_buffer) = self.render_buffer() else {
            return;
        };

        let res_scalar = cmp::min(window_width / HOR_RES, window_height / VER_RES);

        let screen_width = HOR_RES * res_scalar;
        let screen_height = VER_RES * res_scalar;

        let x_margin = (window_width - screen_width) / 2;
        let y_margin = (window_height - screen_height) / 2;

        render_buffer.fill(border_col);

        for (idx, &state) in framebuffer.iter().enumerate() {
            let color = if state { active_col } else { inactive_col };

            #[allow(clippy::cast_possible_truncation)]
            let idx = idx as u32;

            let x_pos = idx % HOR_RES;
            let y_pos = idx / HOR_RES;

            let screen_start = (y_margin * window_width) + x_margin;
            let block_start =
                screen_start + (y_pos * window_width * res_scalar) + (x_pos * res_scalar);

            for i in 0..res_scalar {
                let row_start = (block_start + (i * window_width)) as usize;
                let row_end = row_start + res_scalar as usize;
                render_buffer[row_start..row_end].fill(color);
            }
        }

        if let Err(e) = render_buffer.present() {
            warn!("Render failed: {e}");
        }
    }
}
