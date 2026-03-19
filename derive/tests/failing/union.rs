use easy_shape::Shape;

#[derive(Shape)]
union Foo {
    a: u8,
    b: i8,
}

fn main() {}
