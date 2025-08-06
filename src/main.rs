use macroquad::prelude::*;
use chaikin::* ;


#[macroquad::main("chaikin")]


async fn main() {
    let mut pts = Vec::new();
    let mut anim = false;
    let mut now = get_time();
    let mut steps = 0;
    let mut ss = Vec::new();

    request_new_screen_size(700., 700.);
    loop {
        clear_background(BLACK);

        draw_text("Click left-button on the mouse to drop a point.", 20., 20., 20.0, WHITE);
        draw_text("Click Enter to start the animation.", 20., 40., 20.0, WHITE);
        draw_text("Click Space to clear the screen.", 20., 60., 20.0, WHITE);
        draw_text(&format!("number of steps : {steps}"), 20., screen_height() - 40., 20.0, WHITE);
        draw_text("Click Escape to exit", 20., screen_height() - 20., 20.0, WHITE);

        if is_mouse_button_pressed(MouseButton::Left) && !anim {
            let p1 = mouse_position();
            pts.push(Point{ x: p1.0, y: p1.1 });
        }

        if !anim {
            for p in &pts {
                draw_circle_lines(p.x, p.y, 2., 1., WHITE);
            }
            ss = pts.clone();
        }

        if is_key_pressed(KeyCode::Enter) && pts.len() > 1 && !anim {
            anim = true;
            now = get_time();
            steps = 0;
        }

        if anim && pts.len() > 1 {
            for i in 0..pts.len() - 1 {
                draw_line(pts[i].x, pts[i].y, pts[i + 1].x, pts[i + 1].y, 2., WHITE);
            }
            for p in &ss {
                draw_circle_lines(p.x, p.y, 2., 1., WHITE);
            }
        }

        if is_key_pressed(KeyCode::Space) {
            pts.clear();
            anim = false;
            steps = 0;
        }

        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        if anim && pts.len() > 2 && get_time() - now >= 0.5 {
            if steps >= 7 {
                pts = ss.clone();
                steps = 0;
                now = get_time();
            } else {
                now = get_time();
                pts = chaikin(&pts);
                steps += 1;
            }
        }
        next_frame().await;
    }
}