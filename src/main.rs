
use eframe::egui::{self, Color32, Stroke};
use std::time::{Duration, Instant};
// Define a 2D point structure
//adds traits
#[derive(Clone, Copy, PartialEq)]
struct Point {
    x: f32,
    y: f32,
}

// Chaikin's algorithm to smooth a set of points
fn chaikin_step(points: &[Point]) -> Vec<Point> {
    let mut new_points = Vec::new();
    new_points.push(points[0]);
    for i in 0..points.len() {
        let p1 = points[i];
        let mut p2 = points[i];
        if i + 1 < points.len() {
            p2 = points[i + 1];
        }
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
    new_points.push(points[points.len() - 1]);

    new_points
}

// state
struct ChaikinApp {
    control_points: Vec<Point>,   // USER points
    current_points: Vec<Point>, // in the start they are just a copy of the control point, Points used in current animation step
    iterations: usize,          // current Chaikin iteration
    max_iterations: usize,      //7
    last_update: Option<Instant>, // second of last animation
    step_duration: Duration,    //1s
    animating: bool,            // start or not
    error_message: Option<String>,
    dragging_point: Option<usize>, // Index of dragged point
    draw_line:bool ,
}

//init the app empty point ,7 inter
impl ChaikinApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        //_cc parameter is unused but required by eframe
        ChaikinApp {
            control_points: Vec::new(),
            current_points: Vec::new(),
            iterations: 0,
            max_iterations: 7,
            last_update: None,
            step_duration: Duration::from_millis(1000), // 1 second per step
            animating: false,
            error_message: None,
            dragging_point: None,
            draw_line:false
        }
    }

    // start   animation
    fn start_animation(&mut self) {
        if self.control_points.is_empty() {
            self.error_message = Some("No points drawn. Please add control points.".to_string());
            return;
        }
        if self.control_points.len() == 1 {
            self.current_points = self.control_points.clone(); //create a deep copy of a value// duplicating values
            self.animating = false;
            return;
        }
        self.current_points = self.control_points.clone();
        self.iterations = 0;
        self.animating = true;
        self.last_update = Some(Instant::now());
        self.error_message = None;
    }

    //bonus delete elem in the canvas
    fn clear(&mut self) {
        self.control_points.clear();
        self.current_points.clear();
        self.iterations = 0;
        self.animating = false;
        self.last_update = None;
        self.error_message = None;
        self.dragging_point = None;
    }
}

impl eframe::App for ChaikinApp {
    //Called each time the UI needs repainting
    //update method  called repeatedly by eframe to handle input, update the state, and draw the ui
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // let input = ctx.input(|i| i.clone());
        // let pointer = input.pointer;

        // if pointer.button_down(PointerButton::Primary) {
        //     println!("Primary mouse button is held down.");
        // }

        // if pointer.button_pressed(PointerButton::Primary) {
        //     println!("Primary mouse button was just pressed.");
        // }
        //  input events
        ctx.input(|i: &egui::InputState| {

            if i.key_pressed(egui::Key::Enter) {
                self.draw_line = true;
                self.start_animation();

            }
            // / close the window
            if i.key_pressed(egui::Key::Escape) {
                println!("hello from exist");
                // self.animating = false; // Stop animation
                // self.dragging_point = None;
                // ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                // std::thread::sleep(std::time::Duration::from_millis(100));
                std::process::exit(0);
            }
            //bonus
            if i.key_pressed(egui::Key::C) {
                self.clear();
            }
        });

        // Handle mouse input for adding and dragging points
        ctx.input(|i| {
            //get current mouse position
            let mouse_pos = i.pointer.latest_pos();
            //if there is  apos mean mouse inside the canvas
            if let Some(pos) = mouse_pos {
                // Add new point on left-click (when not animating and not dragging)
                if i.pointer.primary_clicked() && !self.animating && self.dragging_point.is_none() {
                    self.control_points.push(Point { x: pos.x, y: pos.y });
                    self.current_points = self.control_points.clone();
                }

                // bonus dragging //onmousedown in js and there is no animation
                if i.pointer.primary_down() && !self.animating {
                    if let Some(idx) = self.dragging_point {
                        // Update the dragged point's position
                        self.control_points[idx] = Point { x: pos.x, y: pos.y };
                        self.current_points = self.control_points.clone();
                    } else if i.pointer.primary_pressed() {
                        // is true only for the single frame in which it clicked
                        // Check if we're starting to drag a point
                        for (idx, &point) in self.control_points.iter().enumerate() {
                            let dist =
                                ((point.x - pos.x).powi(2) + (point.y - pos.y).powi(2)).sqrt();

                            if dist < 10.0 {
                                //near a point by 10 pixels start dragging
                                self.dragging_point = Some(idx);
                                // / we found the point exist the loop
                                break;
                            }
                        }
                    }
                } else {
                    // stop dragging point onmouseup
                    self.dragging_point = None;
                }
            }
        });

        // Update animation
        if self.animating && self.last_update.is_some() && self.iterations < self.max_iterations {
            // if 1s is elapsed from the last animation
            if self.last_update.unwrap().elapsed() >= self.step_duration {
                self.current_points = chaikin_step(&self.current_points);
                self.iterations += 1;
                //reset time to cueent animation time
                self.last_update = Some(Instant::now());
                if self.iterations >= self.max_iterations {
                    self.animating = false;
                    // init app and restart animation
                    self.start_animation();
                }
                ctx.request_repaint();
            }
        }

        // Draw
        egui::CentralPanel::default().show(ctx, |ui| {
            // Painting block
            {
                let painter = ui.painter();

                // Draw control points
                for &point in &self.control_points {
                    painter.circle_stroke(
                        egui::pos2(point.x, point.y),
                        3.0,
                        Stroke {
                            width: 1.0,
                            color: Color32::from_rgb(255, 255, 255),
                        },
                    );
                }
                //egui::Color32::from_rgb(247, 121, 75)
                // Draw lines (or single point)
                if self.current_points.len() == 1 {
                    painter.circle_stroke(
                        egui::pos2(self.current_points[0].x, self.current_points[0].y),
                        3.0,
                        Stroke {
                            width: 1.0,
                            //green color
                            color: Color32::from_rgb(255, 255, 255),
                        },
                    );
                    // painter.circle_filled(
                    //     egui::pos2(self.current_points[0].x, self.current_points[0].y),
                    //     5.0,
                    //     egui::Color32::WHITE,
                    // );
                } else if self.current_points.len() >= 2 && self.draw_line {
                    let mut prev_point = self.current_points[0];
                    for &point in &self.current_points[1..] {
                        painter.line_segment(
                            [
                                egui::pos2(prev_point.x, prev_point.y),
                                egui::pos2(point.x, point.y),
                            ],
                            //green color
                            Stroke::new(1.0, egui::Color32::WHITE),
                        );
                        //update the prev point for next iteration
                        prev_point = point;
                    }
                }
            } // Painter goes out of scope here

            // UI elements that require mutable access to ui
            if let Some(msg) = &self.error_message {
                ui.label(egui::RichText::new(msg).color(egui::Color32::RED));
            }

            ui.label(format!(
                "Iteration: {}/{}",
                self.iterations, self.max_iterations
            ));

            if ui.button("Clear Canvas").clicked() {
                self.clear();
            }
        });

        // repaint on  dragging or animation
        if self.animating || self.dragging_point.is_some() {
            ctx.request_repaint();
        }
    }
}
//immediate-mode GUI
fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 600.0]),
        centered: true,
        ..Default::default()
    };
    // let native_options = eframe::NativeOptions::default();
    //start the app
    eframe::run_native(
        "chaikin",
        native_options,
        //allocate memory on the heap
        //create a boxed closure (a function that can be passed around)
        Box::new(|cc| Ok(Box::new(ChaikinApp::new(cc)))),
        //creates a new instance of your application ChaikinApp struct
        //eframe needs to own the application state and manage its lifetime. The Box ensures the state is stored on the heap
    )
}

/*
escape for exit after animation
enter should start the drawing
first and last point should stay in there places

*/
