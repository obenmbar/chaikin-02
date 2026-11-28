#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

pub fn chaikin_step(points: &[Point]) -> Vec<Point> {
    if points.len() <= 2 {
        return points.to_vec();
    }

    let mut result = Vec::with_capacity(points.len() * 2 - 2);

    for pair in points.windows(2) {
        let p0 = pair[0];
        let p1 = pair[1];

        let q = Point::new(
            0.75 * p0.x + 0.25 * p1.x,
            0.75 * p0.y + 0.25 * p1.y,
        );

        let r = Point::new(
            0.25 * p0.x + 0.75 * p1.x,
            0.25 * p0.y + 0.75 * p1.y,
        );

        result.push(q);
        result.push(r);
    }

    result
}

pub fn chaikin_steps(points: &[Point], steps: usize) -> Vec<Point> {
    let mut current = points.to_vec();
    for _ in 0..steps {
        if current.len() <= 2 {
            break;
        }
        current = chaikin_step(&current);
    }
    current
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_close(a: Point, b: Point) -> bool {
        (a.x - b.x).abs() < 0.0001 && (a.y - b.y).abs() < 0.0001
    }

    #[test]
    fn test_one_iteration_coordinates() {
        let points = vec![
            Point::new(0.0, 0.0),
            Point::new(4.0, 8.0),
            Point::new(8.0, 0.0),
        ];

        let res = chaikin_step(&points);
        assert_eq!(res.len(), 4);
        assert!(is_close(res[0], Point::new(1.0, 2.0)));
        assert!(is_close(res[1], Point::new(3.0, 6.0)));
        assert!(is_close(res[2], Point::new(5.0, 6.0)));
        assert!(is_close(res[3], Point::new(7.0, 2.0)));
    }

    #[test]
    fn test_points_count() {
        let points = vec![
            Point::new(0.0, 0.0),
            Point::new(10.0, 20.0),
            Point::new(30.0, 20.0),
            Point::new(40.0, 0.0),
        ];

        
        let step1 = chaikin_step(&points);
        assert_eq!(step1.len(), 6);
    }

    #[test]
    fn test_edge_cases() {
        assert!(chaikin_step(&[]).is_empty());

        let one = vec![Point::new(5.0, 5.0)];
        assert_eq!(chaikin_step(&one).len(), 1);

        let two = vec![Point::new(0.0, 0.0), Point::new(10.0, 10.0)];
        assert_eq!(chaikin_step(&two).len(), 2);
    }
}