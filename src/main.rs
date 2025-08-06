use macroquad::{
    miniquad::window::{screen_size, set_window_position},
    prelude::*,
};

// points struct
#[derive(Clone, Copy, PartialEq)]
struct Point {
    x: f32,
    y: f32,
}

// Chaikin's algorithm to smooth a set of points
fn chaikin_step(points: &[Point]) -> Vec<Point> {
    let mut new_points = Vec::new();
    for i in 0..points.len() - 1 {
        let p1 = points[i];
        let p2 = points[i + 1];
        // add point 1/4
        new_points.push(Point {
            x: 0.75 * p1.x + 0.25 * p2.x,
            y: 0.75 * p1.y + 0.25 * p2.y,
        });
        //  3/4
        new_points.push(Point {
            x: 0.25 * p1.x + 0.75 * p2.x,
            y: 0.25 * p1.y + 0.75 * p2.y,
        });
    }
    new_points
}

// App state
struct Model {
    control_points: Vec<Point>, // USER points
    current_points: Vec<Point>, // in the start they are just a copy of the control point, Points used in current animation step
    iterations: usize,          // current Chaikin iteration
    max_iterations: usize,      //7
    last_update: f32,           // second of last animation
    step_duration: f32,         //1s
    animating: bool,            // start or not
    error_message: Option<String>,
    dragging_point: Option<usize>, // Index of dragged point
}

// window title and make the main async
fn window_conf() -> Conf {
    Conf {
        window_title: "chaikin algo".to_string(),
        window_width: 800,
        window_height: 600,
        ..Default::default()
    }
}

//   window_resizable: (), icon: (), platform: () }
//cacroquad uses async/await for its event loop
#[macroquad::main(window_conf)]
async fn main() {
    // / init the app state

    let mut model = Model {
        control_points: Vec::new(),
        current_points: Vec::new(),
        iterations: 0,
        max_iterations: 7,
        last_update: 0.0,
        step_duration: 1.0,
        animating: false,
        error_message: None,
        dragging_point: None,
    };
    let monitor_size = screen_size();
    let window_size = (800.0, 600.0);
    set_window_position(
        ((monitor_size.0 - window_size.0) / 2.0) as u32,
        ((monitor_size.1 - window_size.1) / 2.0) as u32,
    );
    // Set window size
    // request_new_screen_size(800.0, 600.0);

    loop {
        // Handle input
        if is_key_pressed(KeyCode::Enter) {
            if model.control_points.is_empty() {
                model.error_message =
                    Some("No points drawn. Please add control points.".to_string());
            } else if model.control_points.len() == 1 {
                model.current_points = model.control_points.clone(); //create a deep copy of a value// duplicating values
                model.animating = false;
            } else {
                model.current_points = model.control_points.clone();
                model.iterations = 0;
                model.animating = true;
                model.last_update = get_time() as f32;
                model.error_message = None;
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            println!("Escape key pressed, closing window");
            std::process::exit(0);
            //break;
        }
        //bonus
        //reset the app state
        if is_key_pressed(KeyCode::C) {
            model.control_points.clear();
            model.current_points.clear();
            model.iterations = 0;
            model.animating = false;
            model.last_update = 0.0;
            model.error_message = None;
            model.dragging_point = None;
        }

        // Handle mouse input for adding and dragging points

        let mouse_pos = mouse_position();
        // Add new point on left-click (when not animating and not dragging)

        if is_mouse_button_pressed(MouseButton::Left)
            && !model.animating
            && model.dragging_point.is_none()
        {
            model.control_points.push(Point {
                x: mouse_pos.0,
                y: mouse_pos.1,
            });
            model.current_points = model.control_points.clone();
        }
        // bonus dragging //onmousedown in js and there is no animation
        if is_mouse_button_down(MouseButton::Left) && !model.animating {
            if let Some(idx) = model.dragging_point {
                model.control_points[idx] = Point {
                    x: mouse_pos.0,
                    y: mouse_pos.1,
                };
                model.current_points = model.control_points.clone();
            } else if is_mouse_button_pressed(MouseButton::Left) {
                // is true only for the single frame in which it clicked
                for (idx, &point) in model.control_points.iter().enumerate() {
                    let dist =
                        ((point.x - mouse_pos.0).powi(2) + (point.y - mouse_pos.1).powi(2)).sqrt();
                    if dist < 10.0 {
                        //near a point by 10 pixels start dragging
                        model.dragging_point = Some(idx);
                        // / we found the point exist the loop
                        break;
                    }
                }
            }
        }
        // stop dragging point onmouseup
        if is_mouse_button_released(MouseButton::Left) {
            model.dragging_point = None;
        }

        //animation
        if model.animating && model.iterations < model.max_iterations {
            let current_time = get_time() as f32;
            // if 1s is elapsed from the last animation
            if current_time - model.last_update >= model.step_duration {
                model.current_points = chaikin_step(&model.current_points);
                model.iterations += 1;
                //reset time to cueent animation time
                model.last_update = current_time;
                if model.iterations >= model.max_iterations {
                    model.animating = false;
                    if model.control_points.len() >= 2 {
                        // init app and restart animation
                        model.current_points = model.control_points.clone();
                        model.iterations = 0;
                        model.animating = true;
                        model.last_update = current_time;
                    }
                }
            }
        }

        // Fill window background with solid color //Draw
        clear_background(BLACK);

        // Draw control points
        for &point in &model.control_points {
            draw_circle_lines(
                point.x,
                point.y,
                5.0,
                1.0,
                Color::from_rgba(247, 121, 75, 255),
            );
            //            draw_circle(point.x, point.y, 5.0, Color::from_rgba(247, 121, 75, 255));
        }

        // Draw current points or line
        if model.current_points.len() == 1 {
            draw_circle(
                model.current_points[0].x,
                model.current_points[0].y,
                5.0,
                WHITE,
            );
        } else if model.current_points.len() >= 2 {
            for i in 0..model.current_points.len() - 1 {
                draw_line(
                    model.current_points[i].x,
                    model.current_points[i].y,
                    model.current_points[i + 1].x,
                    model.current_points[i + 1].y,
                    2.0,
                    WHITE,
                );
            }
        }

        //   iteration count
        draw_text(
            &format!("Iteration: {}/{}", model.iterations, model.max_iterations),
            20.0,
            40.0,
            30.0,
            WHITE,
        );

        // Draw error message
        if let Some(msg) = &model.error_message {
            draw_text(msg, 20.0, 80.0, 30.0, RED);
        }
        println!("wait for the next frame!!!");
        next_frame().await;
    }
}
