use easy_shape::Shape;
#[derive(Shape)]
enum ShapeEnum {
    Circle(f32),
    Rectangle(f32, f32),
    Triangle(f32, f32, f32),
}

fn main() {}
