use std::collections::{BTreeMap, HashMap};

type Static<T> = &'static T;

pub trait HasShape {
    const SHAPE: Shape;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NamedField {
    pub name: Static<str>,
    pub shape: Shape,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fields {
    Unit,
    NewType(Static<Shape>),
    Tuple(Static<[Shape]>),
    Named(Static<[NamedField]>),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NamedBagOfFields {
    pub name: Static<str>,
    pub fields: Fields,
}

pub type Struct = NamedBagOfFields;
pub type Variant = NamedBagOfFields;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Enum {
    pub name: Static<str>,
    pub variants: Static<[Variant]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Bool,
    I8, I16, I32, I64,
    U8, U16, U32, U64,
    F32, F64,
    Char,
    String,
    ByteArray,
    Option(Static<Shape>),
    Unit,
    Sequence(Static<Shape>),
    Tuple(Static<[Shape]>),
    Map(Static<Shape>, Static<Shape>),
    Struct(Static<Struct>),
    Enum(Static<Enum>),
}

macro_rules! parameterless_shape {
    ($typ:ty, $shape:ident) => {
        impl HasShape for $typ {
            const SHAPE: Shape = Shape::$shape;
        }
    };
}

parameterless_shape!(bool, Bool);
parameterless_shape!(i8, I8);
parameterless_shape!(i16, I16);
parameterless_shape!(i32, I32);
parameterless_shape!(i64, I64);
parameterless_shape!(u8, U8);
parameterless_shape!(u16, U16);
parameterless_shape!(u32, U32);
parameterless_shape!(u64, U64);
parameterless_shape!(f32, F32);
parameterless_shape!(f64, F64);
parameterless_shape!(char, Char);
parameterless_shape!(String, String);
parameterless_shape!((), Unit);

impl<T: HasShape> HasShape for Option<T> {
    const SHAPE: Shape = Shape::Option(&T::SHAPE);
}

impl<K: HasShape, V: HasShape> HasShape for HashMap<K, V> {
    const SHAPE: Shape = Shape::Map(&K::SHAPE, &V::SHAPE);
}
impl<K: HasShape, V: HasShape> HasShape for BTreeMap<K, V> {
    const SHAPE: Shape = Shape::Map(&K::SHAPE, &V::SHAPE);
}

impl<T: HasShape> HasShape for &T {
    const SHAPE: Shape = T::SHAPE;
}
impl<T: HasShape> HasShape for &mut T {
    const SHAPE: Shape = T::SHAPE;
}
impl<T: HasShape> HasShape for Box<T> {
    const SHAPE: Shape = T::SHAPE;
}
impl<T: HasShape> HasShape for std::rc::Rc<T> {
    const SHAPE: Shape = T::SHAPE;
}
impl<T: HasShape> HasShape for std::sync::Arc<T> {
    const SHAPE: Shape = T::SHAPE;
}
impl<T: HasShape> HasShape for Vec<T> {
    const SHAPE: Shape = Shape::Sequence(&T::SHAPE);
}

impl<T: HasShape> HasShape for [T] {
    const SHAPE: Shape = Shape::Sequence(&T::SHAPE);
}
impl<T: HasShape, const N: usize> HasShape for [T; N] {
    const SHAPE: Shape = Shape::Sequence(&T::SHAPE);
}
impl<T: HasShape> HasShape for std::collections::HashSet<T> {
    const SHAPE: Shape = Shape::Sequence(&T::SHAPE);
}
impl<T: HasShape> HasShape for std::collections::BTreeSet<T> {
    const SHAPE: Shape = Shape::Sequence(&T::SHAPE);
}

macro_rules! impl_tuple {
    ($($T:ident),+) => {
        impl<$($T: HasShape),+> HasShape for ($($T,)+) {
            const SHAPE: Shape = Shape::Tuple(&[$($T::SHAPE),+]);
        }
    };
}

impl_tuple!(A);
impl_tuple!(A, B);
impl_tuple!(A, B, C);
impl_tuple!(A, B, C, D);
impl_tuple!(A, B, C, D, E);
impl_tuple!(A, B, C, D, E, F);
impl_tuple!(A, B, C, D, E, F, G);
impl_tuple!(A, B, C, D, E, F, G, H);
impl_tuple!(A, B, C, D, E, F, G, H, I);
impl_tuple!(A, B, C, D, E, F, G, H, I, J);
impl_tuple!(A, B, C, D, E, F, G, H, I, J, K);
impl_tuple!(A, B, C, D, E, F, G, H, I, J, K, L);
impl_tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M);
impl_tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M, N);
impl_tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O);
impl_tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);
impl_tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q);

#[cfg(feature = "derive")]
pub use easy_shape_derive::Shape;