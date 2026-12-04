use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

// -------------------------
// ROAD
// -------------------------

pub struct Road {
    pub bounds: Rect,
}

impl Road {
    pub fn new(bounds: Rect) -> Self {
        Self { bounds }
    }

    pub fn render(&self, canvas: &mut Canvas<Window>) {
        canvas.set_draw_color(Color::RGB(55, 55, 55));
        canvas.fill_rect(self.bounds).unwrap();
    }
}