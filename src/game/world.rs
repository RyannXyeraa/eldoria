use macroquad::prelude::*;

const TILE_SIZE: f32 = 48.0;

pub fn draw_world() {
    let width = screen_width();
    let height = screen_height();

    let columns = (width / TILE_SIZE).ceil() as i32 + 1;
    let rows = (height / TILE_SIZE).ceil() as i32 + 1;

    let grass_a = Color::from_rgba(75, 125, 75, 255);
    let grass_b = Color::from_rgba(81, 133, 79, 255);

    // Grass tiles
    for y in 0..rows {
        for x in 0..columns {
            let color = if (x + y) % 2 == 0 { grass_a } else { grass_b };

            draw_rectangle(
                x as f32 * TILE_SIZE,
                y as f32 * TILE_SIZE,
                TILE_SIZE,
                TILE_SIZE,
                color,
            );
        }
    }

    // Decorative trees
    let trees = [
        (100.0, 120.0),
        (250.0, 180.0),
        (450.0, 100.0),
        (width - 100.0, 160.0),
        (width - 180.0, height - 120.0),
        (180.0, height - 160.0),
    ];

    for (x, y) in trees {
        draw_tree(x, y);
    }
}

fn draw_tree(x: f32, y: f32) {
    // Shadow
    draw_ellipse(
        x,
        y + 12.0,
        20.0,
        9.0,
        0.0,
        Color::from_rgba(35, 65, 40, 100),
    );

    // Trunk
    draw_rectangle(
        x - 6.0,
        y - 4.0,
        12.0,
        25.0,
        Color::from_rgba(110, 75, 45, 255),
    );

    // Leaves
    draw_circle(x, y - 12.0, 23.0, Color::from_rgba(38, 91, 53, 255));

    draw_circle(x - 10.0, y - 8.0, 14.0, Color::from_rgba(51, 113, 63, 255));
}
