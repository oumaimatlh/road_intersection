extern crate sdl2; 

use sdl2::pixels::Color;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use std::time::Duration;

mod objects;
use objects::*;
 
pub fn main() {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window("Road Intersection Simulation", 800, 800)
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas().build().unwrap();

    let mut event_pump = sdl_context.event_pump().unwrap();

    let mut intersection = Intersection::new();

    // Temporary demonstration vehicles
    intersection.vehicles.push(
        Vehicle::new(100, 430, Direction::East, Route::Straight)
    );

    intersection.vehicles.push(
        Vehicle::new(700, 370, Direction::West, Route::Left)
    );

    intersection.vehicles.push(
        Vehicle::new(430, 700, Direction::North, Route::Right)
    );

    intersection.vehicles.push(
        Vehicle::new(370, 100, Direction::South, Route::Straight)
    );

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,

                _ => {}
            }
        }

        // Background
        canvas.set_draw_color(Color::RGB(45, 110, 55));
        canvas.clear();

        // Render intersection
        intersection.render(&mut canvas);

        canvas.present();

        std::thread::sleep(Duration::from_millis(16));
    }
}