use macroquad::prelude::*;

const RADIUS: f32 = 55.0;

fn center() -> Vec2 {
    vec2(95.0, screen_height() - 105.0)
}

pub fn get_direction() -> Vec2 {
    let mut direction = Vec2::ZERO;
    let base = center();

    // Touch input
    for touch in touches() {
        let delta = touch.position - base;

        if delta.length() <= RADIUS * 1.8 {
            direction = delta / RADIUS;

            if direction.length() > 1.0 {
                direction = direction.normalize();
            }

            break;
        }
    }

    // Keyboard input for desktop testing
    if is_key_down(KeyCode::W) {
        direction.y -= 1.0;
    }

    if is_key_down(KeyCode::S) {
        direction.y += 1.0;
    }

    if is_key_down(KeyCode::A) {
        direction.x -= 1.0;
    }

    if is_key_down(KeyCode::D) {
        direction.x += 1.0;
    }

    if direction.length() > 1.0 {
        direction = direction.normalize();
    }

    direction
}

pub fn draw_joystick() {
    let base = center();

    draw_circle(base.x, base.y, RADIUS, Color::from_rgba(25, 30, 45, 150));

    draw_circle_lines(
        base.x,
        base.y,
        RADIUS,
        3.0,
        Color::from_rgba(210, 210, 230, 180),
    );

    draw_circle(base.x, base.y, 23.0, Color::from_rgba(190, 190, 215, 180));
}
