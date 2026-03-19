use easy_shape::Shape;

struct NoSchema;

#[derive(Shape)]
enum Foo {
    Bar(NoSchema),
}

fn main() {}
