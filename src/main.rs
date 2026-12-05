
mod road;
mod vehicles;
mod traffic_light;

use macroquad::prelude::*;
use road::*;
use traffic_light::*;

#[macroquad::main(conf_wind)]
async fn main() {
    let mut timer = 0.0;
    let duration = 5.0;

    let mut north_south_green = true;

    loop {
        clear_background(BLACK);

        update_traffic_lights(&mut timer, duration, &mut north_south_green);

        draw_roads();

        draw_traffic_lights(north_south_green);

        next_frame().await;
    }
}

fn conf_wind() -> Conf {
    Conf {
        window_height: 700,
        window_width: 700,
        window_resizable: false,
        ..Default::default()
    }
}
