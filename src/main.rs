use macroquad::prelude::*;
use chaikin::* ;

#[macroquad::main("MyGame")]



async fn main() {
    let mut pts = Vec::new();
    let mut anim = false;
    let mut draw = false;
    let mut now = get_time();
    let steps = 0;
    // let mut seed = 0;
    let mut ss = Vec::new();

    request_new_screen_size(700., 700.);
    loop {
        clear_background(BLACK);

        draw_text("Click left-button on the mouse to drop a point.", 20., 20., 20.0, WHITE );
        draw_text("Click Enter to start the animation.", 20., 40., 20.0, WHITE );
        draw_text("Click Space to clear the screen.", 20., 60., 20.0, WHITE );

        if is_mouse_button_pressed(MouseButton::Left) && !anim{
            let p1: (f32, f32) = mouse_position();
            pts.push(Point{ x: p1.0, y: p1.1 });
        }
        if !anim{
            for i in 0..pts.len() {
            let p = &pts[i];
            draw_circle_lines(p.x, p.y, 2.,1., WHITE);
            }
            ss = pts.clone();
        }

        if is_key_pressed(KeyCode::Enter) {
            anim = true;
        }
        if anim && pts.len() > 1 {
            let mut pt0 = pts[0].clone();
            for i in 1..pts.len() {
                draw_line(pt0.x, pt0.y, pts[i].x, pts[i].y, 2., WHITE); 
                pt0 = pts[i].clone();
            }
        }

        if is_key_pressed(KeyCode::Space) {
            pts.clear();
        }
        if is_key_pressed(KeyCode::Escape) {
            pts.clear();
            break;
        }

        if anim && pts.len() > 2 && get_time() - now >= 0.5  {
            if steps >= 7 {
                anim = false;
                pts = ss.clone();
                steps = 0;
                now = get_time();
                draw = false;
                continue;
            }
        for i in 0..pts.len() {
            let p = &pts[i];
            draw_circle_lines(p.x, p.y, 2.,1., WHITE);
        }
            now = get_time();
            draw = true;
            let new_pts = Chaikin(&pts);
            pts = new_pts;

            steps += 1;
        }

        next_frame().await
    }
}