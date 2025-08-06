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
    if points.len() < 2 {
        return points.clone();
    }
    
    let mut a = Vec::new();
    
    for i in 0..points.len() - 1 {
        let p1 = &points[i];
        let p4 = &points[i + 1];
        
        let p2 = Point::new(
            p1.x * 0.75 + p4.x * 0.25,
            p1.y * 0.75 + p4.y * 0.25,
        );
        
        let p3 = Point::new(
            p1.x * 0.25 + p4.x * 0.75,
            p1.y * 0.25 + p4.y * 0.75,
        );
        
        a.push(p3);
        a.push(p2);
    }
    
    a
}
