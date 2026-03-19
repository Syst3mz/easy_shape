use easy_shape::Shape;
use std::collections::{BTreeMap, HashMap};

#[derive(Shape)]
struct Foo {
    items: Vec<u8>,
    lookup: HashMap<String, i32>,
    ordered: BTreeMap<String, i32>,
}

fn main() {}
