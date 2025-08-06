use minifb::{Key, MouseButton, MouseMode, Window, WindowOptions};
use tiny_skia::*;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;
const MAX_STEPS: usize = 7;
const STEP_INTERVAL_MS: u128 = 800;

#[derive(Clone, Copy)]
struct Point {
    x: f32,
    y: f32,
}

fn chaikin(points: &[Point]) -> Vec<Point> {
    let mut new_points = Vec::new();
    for i in 0..points.len() - 1 {
        let p0 = points[i];
        let p1 = points[i + 1];

        let q = Point {
            x: 0.75 * p0.x + 0.25 * p1.x,
            y: 0.75 * p0.y + 0.25 * p1.y,
        };
        let r = Point {
            x: 0.25 * p0.x + 0.75 * p1.x,
            y: 0.25 * p0.y + 0.75 * p1.y,
        };

        new_points.push(q);
        new_points.push(r);
    }
    new_points
}

fn generate_steps(points: &[Point]) -> Vec<Vec<Point>> {
    let mut steps = vec![points.to_vec()];
    for _ in 0..MAX_STEPS {
        let next = chaikin(steps.last().unwrap());
        steps.push(next);
    }
    steps
}

fn draw(pixmap: &mut Pixmap, points: &[Point], control_points: &[Point]) {
    let mut paint = Paint::default();
    paint.set_color(Color::from_rgba8(0, 255, 0, 255)); // Green lines

    // Draw lines
    if points.len() >= 2 {
        let mut pb = PathBuilder::new();
        pb.move_to(points[0].x, points[0].y);
        for p in &points[1..] {
            pb.line_to(p.x, p.y);
        }
        let path = pb.finish().unwrap();
        let stroke = Stroke { width: 2.0, ..Default::default() };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }

    // Draw control points (red circles)
    paint.set_color(Color::from_rgba8(255, 0, 0, 255));
    for p in control_points {
        let mut pb = PathBuilder::new();
        pb.push_circle(p.x, p.y, 4.0);
        let path = pb.finish().unwrap();
        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }
}

fn main() {
    let mut window = Window::new("Chaikin Curve Animation - ESC to exit", WIDTH, HEIGHT, WindowOptions::default()).unwrap();
    let mut buffer = vec![0u32; WIDTH * HEIGHT];
    let mut control_points: Vec<Point> = Vec::new();
    let mut steps: Vec<Vec<Point>> = Vec::new();
    let mut step_index = 0;
    let mut animating = false;
    let mut last_step_time = std::time::Instant::now();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        // Mouse input
        if let Some((mx, my)) = window.get_mouse_pos(MouseMode::Discard) {
            if window.get_mouse_down(MouseButton::Left) && !animating {
                control_points.push(Point { x: mx, y: my });
            }
        }

        // Key input
        if window.is_key_pressed(Key::Enter, minifb::KeyRepeat::No) {
            match control_points.len() {
                0 => {} // Do nothing
                1 | 2 => {
                    steps = vec![control_points.clone()];
                    animating = true;
                    step_index = 0;
                    last_step_time = std::time::Instant::now();
                }
                _ => {
                    steps = generate_steps(&control_points);
                    animating = true;
                    step_index = 0;
                    last_step_time = std::time::Instant::now();
                }
            }
        }

        // Animate steps
        if animating && last_step_time.elapsed().as_millis() > STEP_INTERVAL_MS {
            step_index = (step_index + 1) % (MAX_STEPS + 1);
            last_step_time = std::time::Instant::now();
        }

        // Draw
        let mut pixmap = Pixmap::new(WIDTH as u32, HEIGHT as u32).unwrap();
        pixmap.fill(Color::from_rgba8(0, 0, 0, 255)); // black background

        let draw_points = if animating && !steps.is_empty() {
            &steps[step_index]
        } else {
            &control_points
        };

        draw(&mut pixmap, draw_points, &control_points);

        // Transfer pixels to minifb buffer
        let data = pixmap.data();
for (i, chunk) in data.chunks(4).enumerate() {
    let r = chunk[0] as u32;
    let g = chunk[1] as u32;
    let b = chunk[2] as u32;
    let a = chunk[3] as u32;
    buffer[i] = (a << 24) | (b << 16) | (g << 8) | r;
}


        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    }
}
