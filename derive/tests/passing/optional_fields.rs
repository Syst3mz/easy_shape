use easy_shape::Shape;
#[derive(Shape)]
struct Foo {
    required: u8,
    optional: Option<String>,
    nested_option: Option<Option<i32>>,
}

fn main() {}
