use easy_shape::Shape;

#[derive(Shape)]
enum Color {
    Rgb(u8, u8, u8),
    Named(String),
}

#[derive(Shape)]
struct Theme {
    primary: Color,
    secondary: Color,
    font_size: u32,
}

fn main() {}
