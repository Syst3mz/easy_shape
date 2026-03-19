use quote::quote;

pub(crate) fn has_shape() -> proc_macro2::TokenStream {
    quote! { easy_shape::HasShape }
}
pub(crate) fn shape_type() -> proc_macro2::TokenStream {
    quote! { easy_shape::Shape }
}
pub(crate) fn named_field() -> proc_macro2::TokenStream {
    quote! { easy_shape::NamedField }
}
pub(crate) fn fields_shape() -> proc_macro2::TokenStream {
    quote! { easy_shape::Fields }
}
pub(crate) fn struct_shape() -> proc_macro2::TokenStream {
    quote! { easy_shape::Struct }
}
pub(crate) fn variant_shape() -> proc_macro2::TokenStream {
    quote! { easy_shape::Variant }
}

pub(crate) fn enum_shape() -> proc_macro2::TokenStream {
    quote! { easy_shape::Enum }
}