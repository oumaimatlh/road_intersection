use crate::vehicles::Direction;
use macroquad::prelude::*;

pub const ROAD_WIDTH: f32 = 200.0;
pub const LANE_WIDTH: f32 = ROAD_WIDTH / 2.0;
pub const LANE_OFFSET: f32 = LANE_WIDTH / 2.0;
const LIGHT_OFFSET: f32 = ROAD_WIDTH / 2.0 + 15.0;

pub fn lane_position(direction: Direction) -> (f32, f32) {
    let centre_x = screen_width() / 2.0;
    let centre_y = screen_height() / 2.0;

    match direction {
        Direction::North => (centre_x - LANE_OFFSET, centre_y),
        Direction::South => (centre_x + LANE_OFFSET, centre_y),
        Direction::East => (centre_x, centre_y - LANE_OFFSET),
        Direction::West => (centre_x, centre_y + LANE_OFFSET),
    }
}

pub fn spawn_position(direction: Direction) -> (f32, f32) {
    let (lane_x, lane_y) = lane_position(direction);

    match direction {
        Direction::North => (lane_x, 0.0),
        Direction::South => (lane_x, screen_height()),
        Direction::East => (screen_width(), lane_y),
        Direction::West => (0.0, lane_y),
    }
}

pub fn stop_line_position(direction: Direction) -> (f32, f32) {
    let centre_x = screen_width() / 2.0;
    let centre_y = screen_height() / 2.0;
    let half_road = ROAD_WIDTH / 2.0;
    let (lane_x, lane_y) = lane_position(direction);

    match direction {
        Direction::North => (lane_x, centre_y - half_road),
        Direction::South => (lane_x, centre_y + half_road),
        Direction::East => (centre_x + half_road, lane_y),
        Direction::West => (centre_x - half_road, lane_y),
    }
}

pub fn lane_length(direction: Direction) -> f32 {
    let (spawn_x, spawn_y) = spawn_position(direction);
    let (stop_x, stop_y) = stop_line_position(direction);

    (stop_x - spawn_x).abs() + (stop_y - spawn_y).abs()
}

pub fn traffic_light_position(direction: Direction) -> (f32, f32) {
    let centre_x = screen_width() / 2.0;
    let centre_y = screen_height() / 2.0;

    match direction {
        Direction::North => (centre_x - LIGHT_OFFSET, centre_y - LIGHT_OFFSET),
        Direction::South => (centre_x + LIGHT_OFFSET, centre_y + LIGHT_OFFSET),
        Direction::West => (centre_x - LIGHT_OFFSET, centre_y + LIGHT_OFFSET),
        Direction::East => (centre_x + LIGHT_OFFSET, centre_y - LIGHT_OFFSET),
    }
}

pub fn draw_roads() {
    let centre_x = screen_width() / 2.0;
    let centre_y = screen_height() / 2.0;

    let half_road = ROAD_WIDTH / 2.0;

    // Roads
    draw_rectangle(
        centre_x - half_road,
        0.0,
        ROAD_WIDTH,
        screen_height(),
        GRAY,
    );

    draw_rectangle(
        0.0,
        centre_y - half_road,
        screen_width(),
        ROAD_WIDTH,
        GRAY,
    );

    // Road separation lines
    draw_line(centre_x, 0.0, centre_x, centre_y - half_road, 5.0, BLACK);

    draw_line(
        centre_x,
        centre_y + half_road,
        centre_x,
        screen_height(),
        5.0,
        BLACK,
    );

    draw_line(0.0, centre_y, centre_x - half_road, centre_y, 5.0, BLACK);

    draw_line(
        centre_x + half_road,
        centre_y,
        screen_width(),
        centre_y,
        5.0,
        BLACK,
    );

    // Dashed lane markings
    let mut y = 0.0;

    while y < screen_height() {
        if y + 35.0 < centre_y - half_road || y > centre_y + half_road {
            draw_rectangle(centre_x - 50.0, y, 6.0, 35.0, YELLOW);
            draw_rectangle(centre_x + 44.0, y, 6.0, 35.0, YELLOW);
        }

        y += 55.0;
    }

    // Horizontal yellow lines
    let mut x = 0.0;

    while x < screen_width() {
        if x + 35.0 < centre_x - half_road || x > centre_x + half_road {
            draw_rectangle(x, centre_y - 50.0, 35.0, 6.0, YELLOW);
            draw_rectangle(x, centre_y + 44.0, 35.0, 6.0, YELLOW);
        }

        x += 55.0;
    }

    // Stop lines, one for each incoming lane.
    draw_line(
        centre_x - half_road,
        centre_y - half_road,
        centre_x,
        centre_y - half_road,
        4.0,
        WHITE,
    );
    draw_line(
        centre_x,
        centre_y + half_road,
        centre_x + half_road,
        centre_y + half_road,
        4.0,
        WHITE,
    );
    draw_line(
        centre_x + half_road,
        centre_y - half_road,
        centre_x + half_road,
        centre_y,
        4.0,
        WHITE,
    );
    draw_line(
        centre_x - half_road,
        centre_y,
        centre_x - half_road,
        centre_y + half_road,
        4.0,
        WHITE,
    );
}
