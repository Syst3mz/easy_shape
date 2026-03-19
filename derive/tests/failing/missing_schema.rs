use easy_shape::Shape;

struct NoSchema;

#[derive(Shape)]
struct Foo {
    a: u8,
    b: NoSchema,
}

fn main() {}
