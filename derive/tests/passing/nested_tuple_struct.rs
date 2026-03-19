use easy_shape::Shape;

#[derive(Shape)]
struct Point(f32, f32);

#[derive(Shape)]
struct Line(Point, Point);

fn main() {}
