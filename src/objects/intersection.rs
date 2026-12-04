use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

use crate::objects::*;

// -------------------------
// INTERSECTION
// -------------------------

pub struct Intersection {
    pub roads: Vec<Road>,
    pub lanes: Vec<Lane>,
    pub traffic_lights: Vec<TrafficLight>,
    pub vehicles: Vec<Vehicle>,
}

impl Intersection {
    pub fn new() -> Self {
        Self {
            roads: vec![
                // Horizontal road
                Road::new(Rect::new(0, 320, 800, 160)),

                // Vertical road
                Road::new(Rect::new(320, 0, 160, 800)),
            ],

            lanes: vec![
                // Eastbound lane (West -> East)
                Lane::new(
                    Direction::East,
                    Rect::new(0, 400, 320, 60),
                    Rect::new(318, 400, 4, 60),
                ),

                // Westbound lane (East -> West)
                Lane::new(
                    Direction::West,
                    Rect::new(480, 340, 320, 60),
                    Rect::new(478, 340, 4, 60),
                ),

                // Northbound lane (South -> North)
                Lane::new(
                    Direction::North,
                    Rect::new(400, 480, 60, 320),
                    Rect::new(400, 478, 60, 4),
                ),

                // Southbound lane (North -> South)
                Lane::new(
                    Direction::South,
                    Rect::new(340, 0, 60, 320),
                    Rect::new(340, 318, 60, 4),
                ),
            ],

            traffic_lights: vec![
                TrafficLight::new(
                    Direction::East, 290, 430, LightState::Red
                ),

                TrafficLight::new(
                    Direction::West, 510, 370, LightState::Green
                ),

                TrafficLight::new(
                    Direction::North, 430, 510, LightState::Red
                ),

                TrafficLight::new(
                    Direction::South, 370, 290, LightState::Green
                ),
            ],

            vehicles: vec![],
        }
    }

    pub fn render(&self, canvas: &mut Canvas<Window>) {
        // Draw roads
        for road in &self.roads {
            road.render(canvas);
        }

        // Draw road markings
        self.render_markings(canvas);

        // Draw stop lines
        for lane in &self.lanes {
            lane.render(canvas);
        }

        // Draw vehicles
        for vehicle in &self.vehicles {
            vehicle.render(canvas);
        }

        // Draw traffic lights on top
        for light in &self.traffic_lights {
            light.render(canvas);
        }
    }

    fn render_markings(&self, canvas: &mut Canvas<Window>) {
        canvas.set_draw_color(Color::RGB(220, 220, 220));

        // Horizontal center line
        for x in (0..320).step_by(40) {
            canvas.fill_rect(Rect::new(x, 398, 22, 4)).unwrap();
        }

        for x in (480..800).step_by(40) {
            canvas.fill_rect(Rect::new(x, 398, 22, 4)).unwrap();
        }

        // Vertical center line
        for y in (0..320).step_by(40) {
            canvas.fill_rect(Rect::new(398, y, 4, 22)).unwrap();
        }

        for y in (480..800).step_by(40) {
            canvas.fill_rect(Rect::new(398, y, 4, 22)).unwrap();
        }
    }
}