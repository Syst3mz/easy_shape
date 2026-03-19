use easy_shape::Shape;

#[derive(Shape)]
enum Mixed {
    Unit,
    NewType(u8),
    Tuple(u8, i32),
    Struct { a: u8, b: String },
}

fn main() {}
