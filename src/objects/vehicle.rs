use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

use crate::objects::enums::{Direction, Route};

// -------------------------
// VEHICLE
// -------------------------

pub struct Vehicle {
    pub x: i32,
    pub y: i32,
    pub direction: Direction,
    pub route: Route,
}

impl Vehicle {
    pub fn new(
        x: i32,
        y: i32,
        direction: Direction,
        route: Route,
    ) -> Self {
        Self {
            x,
            y,
            direction,
            route,
        }
    }

    // Route determines the vehicle color.
    pub fn color(&self) -> Color {
        match self.route {
            Route::Straight => Color::RGB(40, 150, 255),
            Route::Left => Color::RGB(255, 210, 30),
            Route::Right => Color::RGB(200, 70, 220),
        }
    }

    pub fn render(&self, canvas: &mut Canvas<Window>) {
        canvas.set_draw_color(self.color());

        // Vehicle orientation determines its dimensions.
        let (width, height) = match self.direction {
            Direction::North | Direction::South => (22, 38),
            Direction::East | Direction::West => (38, 22),
        };

        canvas.fill_rect(Rect::new(
            self.x - width / 2,
            self.y - height / 2,
            width as u32,
            height as u32,
        )).unwrap();

        // Windshield
        canvas.set_draw_color(Color::RGB(35, 35, 45));

        let windshield = match self.direction {
            Direction::North | Direction::South => {
                Rect::new(self.x - 7, self.y - 5, 14, 10)
            }
            Direction::East | Direction::West => {
                Rect::new(self.x - 5, self.y - 7, 10, 14)
            }
        };

        canvas.fill_rect(windshield).unwrap();
    }
}