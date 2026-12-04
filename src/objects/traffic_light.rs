use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

use crate::objects::enums::{Direction, LightState};

// -------------------------
// TRAFFIC LIGHT
// -------------------------

pub struct TrafficLight {
    pub direction: Direction,
    pub x: i32,
    pub y: i32,
    pub state: LightState,
}

impl TrafficLight {
    pub fn new(
        direction: Direction,
        x: i32,
        y: i32,
        state: LightState,
    ) -> Self {
        Self {
            direction,
            x,
            y,
            state,
        }
    }

    pub fn render(&self, canvas: &mut Canvas<Window>) {
        // Light housing
        canvas.set_draw_color(Color::RGB(25, 25, 25));

        canvas.fill_rect(Rect::new(
            self.x - 10,
            self.y - 10,
            20,
            20,
        )).unwrap();

        // Active light
        let color = match self.state {
            LightState::Red => Color::RGB(255, 0, 0),
            LightState::Green => Color::RGB(0, 220, 0),
        };

        canvas.set_draw_color(color);

        canvas.fill_rect(Rect::new(
            self.x - 6,
            self.y - 6,
            12,
            12,
        )).unwrap();
    }
}