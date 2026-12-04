use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

use crate::objects::enums::Direction;

// -------------------------
// LANE
// -------------------------

pub struct Lane {
    pub direction: Direction,
    pub bounds: Rect,
    pub stop_line: Rect,
}

impl Lane {
    pub fn new(
        direction: Direction,
        bounds: Rect,
        stop_line: Rect,
    ) -> Self {
        Self {
            direction,
            bounds,
            stop_line,
        }
    }

    pub fn render(&self, canvas: &mut Canvas<Window>) {
        canvas.set_draw_color(Color::RGB(255, 255, 255));
        canvas.fill_rect(self.stop_line).unwrap();
    }
}