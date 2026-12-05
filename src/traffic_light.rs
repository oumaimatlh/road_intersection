use crate::road::traffic_light_position;
use crate::vehicles::Direction;
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LightState {
    Red,
    Green,
}

pub fn update_traffic_lights(timer: &mut f64, duration: f64, north_south_green: &mut bool) {
    *timer += get_frame_time() as f64;

    if *timer >= duration {
        *timer = 0.0;
        *north_south_green = !*north_south_green;
    }
}

pub fn state_for_approach(direction: Direction, north_south_green: bool) -> LightState {
    let north_south_approach = matches!(direction, Direction::North | Direction::South);
    let green = north_south_green == north_south_approach;

    if green {
        LightState::Green
    } else {
        LightState::Red
    }
}

pub fn draw_light(x: f32, y: f32, state: LightState) {
    draw_rectangle(
        x - 10.0,
        y - 10.0,
        20.0,
        20.0,
        Color::from_rgba(25, 25, 25, 255),
    );

    let color = match state {
        LightState::Red => RED,
        LightState::Green => GREEN,
    };

    draw_circle(x, y, 6.0, color);
}

pub fn draw_traffic_lights(north_south_green: bool) {
    let approaches = [
        Direction::North,
        Direction::South,
        Direction::West,
        Direction::East,
    ];

    for direction in approaches {
        let (x, y) = traffic_light_position(direction);
        draw_light(x, y, state_for_approach(direction, north_south_green));
    }
}
