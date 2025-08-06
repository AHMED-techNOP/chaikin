use macroquad::prelude::*;
use chaikin::* ;

#[macroquad::main("MyGame")]



async fn main() {
    let mut pts = Vec::new();
    let mut anim = false;
    // let mut draw = false;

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
        for i in 0..pts.len() {
            let p = &pts[i];
            draw_circle_lines(p.x, p.y, 2.,1., WHITE);
        }
        if is_key_pressed(KeyCode::Enter) {
            anim = true;
        }
        if anim{
            let mut pt0 = pts[0].clone();
            for i in 1..pts.len() {
                draw_line(pt0.x, pt0.y, pts[i].x, pts[i].y, 2., WHITE); 
                pt0 = pts[i].clone();
            }
        }

        if is_key_pressed(KeyCode::Space) {
            pts.clear();
            anim = false;
        }
        if is_key_pressed(KeyCode::Escape) {
            pts.clear();
            break;
        }

        next_frame().await
    }
}