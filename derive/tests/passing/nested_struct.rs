use easy_shape::Shape;

#[derive(Shape)]
struct Inner {
    x: u8,
    y: u8,
}

#[derive(Shape)]
struct Outer {
    inner: Inner,
    name: String,
}

fn main() {}
