use easy_shape::{Enum, Fields, HasShape, NamedBagOfFields, NamedField, Shape, Struct};
use std::collections::{BTreeMap, HashMap};

#[derive(Shape)]
struct UnitStruct;

#[derive(Shape)]
struct NewTypeStruct(u8);

#[derive(Shape)]
struct TupleStruct(u8, i32);

#[derive(Shape)]
struct InnerStruct {
    x: f32,
    y: f32,
}

#[derive(Shape)]
struct MiddleStruct {
    inner: InnerStruct,
    label: String,
}

#[derive(Shape)]
struct DeepStruct {
    middle: MiddleStruct,
    flag: bool,
}

#[derive(Shape)]
enum ComplexEnum {
    Unit,
    NewType(u8),
    Tuple(u8, i32),
    Struct { a: u8, b: String },
}

#[derive(Shape)]
struct Torture {
    a_bool: bool,
    a_i8: i8,
    a_i16: i16,
    a_i32: i32,
    a_i64: i64,
    a_u8: u8,
    a_u16: u16,
    a_u32: u32,
    a_u64: u64,
    a_f32: f32,
    a_f64: f64,
    a_char: char,
    a_string: String,
    a_vec: Vec<u8>,
    a_map: HashMap<String, i32>,
    a_btree: BTreeMap<String, i32>,
    a_option: Option<u8>,
    a_nested_option: Option<Option<u8>>,
    a_unit_struct: UnitStruct,
    a_newtype_struct: NewTypeStruct,
    a_tuple_struct: TupleStruct,
    a_inner_struct: InnerStruct,
    a_middle_struct: MiddleStruct,
    a_deep_struct: DeepStruct,
    a_enum: ComplexEnum,
}

fn main() {
    assert_eq!(UnitStruct::SHAPE, Shape::Struct(&Struct {
        name: "UnitStruct",
        fields: Fields::Unit,
    }));

    assert_eq!(NewTypeStruct::SHAPE, Shape::Struct(&Struct {
        name: "NewTypeStruct",
        fields: Fields::NewType(&Shape::U8),
    }));

    assert_eq!(TupleStruct::SHAPE, Shape::Struct(&Struct {
        name: "TupleStruct",
        fields: Fields::Tuple(&[Shape::U8, Shape::I32]),
    }));

    assert_eq!(InnerStruct::SHAPE, Shape::Struct(&Struct {
        name: "InnerStruct",
        fields: Fields::Named(&[
            NamedField { name: "x", shape: Shape::F32 },
            NamedField { name: "y", shape: Shape::F32 },
        ]),
    }));

    assert_eq!(MiddleStruct::SHAPE, Shape::Struct(&Struct {
        name: "MiddleStruct",
        fields: Fields::Named(&[
            NamedField { name: "inner", shape: InnerStruct::SHAPE },
            NamedField { name: "label", shape: Shape::String },
        ]),
    }));

    assert_eq!(DeepStruct::SHAPE, Shape::Struct(&Struct {
        name: "DeepStruct",
        fields: Fields::Named(&[
            NamedField { name: "middle", shape: MiddleStruct::SHAPE },
            NamedField { name: "flag", shape: Shape::Bool },
        ]),
    }));

    assert_eq!(ComplexEnum::SHAPE, Shape::Enum(&Enum {
        name: "ComplexEnum",
        variants: &[
            NamedBagOfFields { name: "Unit", fields: Fields::Unit },
            NamedBagOfFields { name: "NewType", fields: Fields::NewType(&Shape::U8) },
            NamedBagOfFields { name: "Tuple", fields: Fields::Tuple(&[Shape::U8, Shape::I32]) },
            NamedBagOfFields { name: "Struct", fields: Fields::Named(&[
                NamedField { name: "a", shape: Shape::U8 },
                NamedField { name: "b", shape: Shape::String },
            ])},
        ],
    }));

    assert_eq!(Torture::SHAPE, Shape::Struct(&Struct {
        name: "Torture",
        fields: Fields::Named(&[
            NamedField { name: "a_bool",           shape: Shape::Bool },
            NamedField { name: "a_i8",             shape: Shape::I8 },
            NamedField { name: "a_i16",            shape: Shape::I16 },
            NamedField { name: "a_i32",            shape: Shape::I32 },
            NamedField { name: "a_i64",            shape: Shape::I64 },
            NamedField { name: "a_u8",             shape: Shape::U8 },
            NamedField { name: "a_u16",            shape: Shape::U16 },
            NamedField { name: "a_u32",            shape: Shape::U32 },
            NamedField { name: "a_u64",            shape: Shape::U64 },
            NamedField { name: "a_f32",            shape: Shape::F32 },
            NamedField { name: "a_f64",            shape: Shape::F64 },
            NamedField { name: "a_char",           shape: Shape::Char },
            NamedField { name: "a_string",         shape: Shape::String },
            NamedField { name: "a_vec",            shape: Shape::Sequence(&Shape::U8) },
            NamedField { name: "a_map",            shape: Shape::Map(&Shape::String, &Shape::I32) },
            NamedField { name: "a_btree",          shape: Shape::Map(&Shape::String, &Shape::I32) },
            NamedField { name: "a_option",         shape: Shape::Option(&Shape::U8) },
            NamedField { name: "a_nested_option",  shape: Shape::Option(&Shape::Option(&Shape::U8)) },
            NamedField { name: "a_unit_struct",    shape: UnitStruct::SHAPE },
            NamedField { name: "a_newtype_struct", shape: NewTypeStruct::SHAPE },
            NamedField { name: "a_tuple_struct",   shape: TupleStruct::SHAPE },
            NamedField { name: "a_inner_struct",   shape: InnerStruct::SHAPE },
            NamedField { name: "a_middle_struct",  shape: MiddleStruct::SHAPE },
            NamedField { name: "a_deep_struct",    shape: DeepStruct::SHAPE },
            NamedField { name: "a_enum",           shape: ComplexEnum::SHAPE },
        ]),
    }));
}