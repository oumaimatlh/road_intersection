use macroquad::prelude::*;

pub fn draw_roads(){

        let centre_x = screen_width() / 2.0;
        let centre_y = screen_height() / 2.0;

        let road_width = 200.0;
        let half_road = road_width / 2.0;

        // Routes
        draw_rectangle(centre_x - half_road, 0.0, road_width, screen_height(),GRAY);
        draw_rectangle( 0.0, centre_y - half_road, screen_width(), road_width, GRAY);

        //Seperation  chaque route  => 2 voies
        draw_line(centre_x, 0.0,centre_x, centre_y - half_road, 5.0, BLACK, );
        draw_line(centre_x, centre_y + half_road,centre_x, screen_height(), 5.0, BLACK,);
        draw_line(0.0, centre_y,centre_x - half_road, centre_y,5.0, BLACK);
        draw_line(centre_x + half_road, centre_y, screen_width(), centre_y, 5.0, BLACK);

        let mut y = 0.0;
        while y < screen_height() {
            if y + 35.0 < centre_y - half_road || y > centre_y + half_road {
                draw_rectangle(centre_x - 50.0, y, 6.0, 35.0, YELLOW);
                draw_rectangle(centre_x + 44.0, y, 6.0, 35.0, YELLOW);
            }
            y += 55.0;
        }
        let mut x = 0.0;
        while x < screen_width() {
            if x + 35.0 < centre_x - half_road || x > centre_x + half_road {
                draw_rectangle(x, centre_y - 50.0, 35.0, 6.0, YELLOW);
                draw_rectangle(x, centre_y + 44.0, 35.0, 6.0, YELLOW);
            }
            x += 55.0;
        }

        let mut x = centre_x - 90.0;
        while x < centre_x + 90.0 {
            draw_rectangle(x, centre_y - half_road - 45.0, 5.0, 40.0, WHITE);
            draw_rectangle(x, centre_y + half_road + 5.0, 5.0, 40.0, WHITE);
            x += 15.0;
        }

        let mut y = centre_y - 90.0;
        while y < centre_y + 90.0 {
            draw_rectangle(centre_x - half_road - 45.0, y, 40.0, 5.0, WHITE);
            draw_rectangle(centre_x + half_road + 5.0, y, 40.0, 5.0, WHITE);
            y += 15.0;
        }
}