mod road;

use macroquad::prelude::*;
use road::draw_roads;

#[macroquad::main(conf_wind)]
async fn main() {
    loop {
        clear_background(BLACK);
        draw_roads(); //Draw road

        next_frame().await;
    }
}

fn conf_wind() -> Conf {
    Conf {
        window_height: 550,
        window_width: 650,
        window_resizable: false,
        ..Default::default()
    }
}
