
use macroquad::prelude::*;

#[derive(Debug, Clone)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    fn new(x: f32, y: f32) -> Self {
        Point { x, y }
    }
}

pub fn Chaikin(points: &Vec<Point>) -> Vec<Point> {
    if points.len() < 3 {
        return points.clone();
    }
    
    let mut a = Vec::new();
    a.push(points[0].clone());
    
    for i in 0..points.len() - 1 {
        let p1 = &points[i];
        let p2 = &points[i + 1];
        
        let q = Point::new(
            p1.x * 0.75 + p2.x * 0.25,
            p1.y * 0.75 + p2.y * 0.25,
        );
        
        let r = Point::new(
            p1.x * 0.25 + p2.x * 0.75,
            p1.y * 0.25 + p2.y * 0.75,
        );
        
        a.push(q);
        a.push(r);
    }
    
    a.push(points[points.len()-1].clone());
    a
}