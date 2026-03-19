use easy_shape::Shape;
#[derive(Shape)]
enum Wrapper {
    Int(i32),
    Text(String),
    Float(f64),
}

fn main() {}
