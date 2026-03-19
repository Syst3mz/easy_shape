use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DataEnum, DataStruct, DeriveInput, Fields, FieldsNamed, FieldsUnnamed};
use crate::consts::*;

mod consts;

type DeriveResult = Result<proc_macro2::TokenStream, syn::Error>;

fn wrap_with_shape(name_ident: &proc_macro2::Ident, tokens: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    let has_shape = has_shape();
    let shape_type = shape_type();
    quote! {
        impl #has_shape for #name_ident {
            const SHAPE: #shape_type = #tokens;  // was SCHEMA
        }
    }
}

fn derive_named_struct(name_ident: &proc_macro2::Ident, fields_named: &FieldsNamed) -> DeriveResult {
    let has_shape = has_shape();
    let named_field_type = named_field();
    let fields_type = fields_shape();
    let struct_shape_type = struct_shape();
    let shape_type = shape_type();

    let fields = fields_named.named.iter().map(|field| {
        let name = field.ident.as_ref().unwrap().to_string();
        let ty = &field.ty;
        quote!(#named_field_type { name: #name, shape: <#ty as #has_shape>::SHAPE })  // was schema:
    });

    let name_string = name_ident.to_string();

    Ok(wrap_with_shape(name_ident, quote!({
        static FIELDS: &[#named_field_type] = &[#(#fields),*];
        static STRUCT_SHAPE: #struct_shape_type = #struct_shape_type {
            name: #name_string,
            fields: #fields_type::Named(FIELDS),
        };
        #shape_type::Struct(&STRUCT_SHAPE)
    })))
}

fn derive_unnamed_struct(name_ident: &proc_macro2::Ident, fields_unnamed: &FieldsUnnamed) -> DeriveResult {
    let has_shape = has_shape();
    let fields_type = fields_shape();
    let struct_shape_type = struct_shape();
    let shape_type = shape_type();

    let name_string = name_ident.to_string();

    if fields_unnamed.unnamed.len() == 1 {
        let ty = &fields_unnamed.unnamed[0].ty;
        Ok(wrap_with_shape(name_ident, quote!({
            static STRUCT_SHAPE: #struct_shape_type = #struct_shape_type {
                name: #name_string,
                fields: #fields_type::NewType(&<#ty as #has_shape>::SHAPE),  // was SCHEMA
            };
            #shape_type::Struct(&STRUCT_SHAPE)
        })))
    } else {
        let fields = fields_unnamed.unnamed.iter().map(|field| {
            let ty = &field.ty;
            quote!(<#ty as #has_shape>::SHAPE)  // was SCHEMA
        });
        Ok(wrap_with_shape(name_ident, quote!({
            static FIELDS: &[#shape_type] = &[#(#fields),*];
            static STRUCT_SHAPE: #struct_shape_type = #struct_shape_type {
                name: #name_string,
                fields: #fields_type::Tuple(FIELDS),
            };
            #shape_type::Struct(&STRUCT_SHAPE)
        })))
    }
}

fn derive_unit_struct(name_ident: &proc_macro2::Ident) -> DeriveResult {
    let fields_type = fields_shape();
    let struct_shape_type = struct_shape();
    let shape_type = shape_type();
    let name_string = name_ident.to_string();
    Ok(wrap_with_shape(name_ident, quote!({
        static STRUCT_SHAPE: #struct_shape_type = #struct_shape_type {
            name: #name_string,
            fields: #fields_type::Unit,
        };
        #shape_type::Struct(&STRUCT_SHAPE)
    })))
}

fn derive_struct(input: &DeriveInput, struct_definition: &DataStruct) -> DeriveResult {
    match &struct_definition.fields {
        Fields::Named(n) => derive_named_struct(&input.ident, n),
        Fields::Unnamed(u) => derive_unnamed_struct(&input.ident, u),
        Fields::Unit => derive_unit_struct(&input.ident),
    }
}

fn derive_unit_variant(variant_name: impl AsRef<str>) -> proc_macro2::TokenStream {
    let variant_name = variant_name.as_ref();
    let variant_type = variant_shape();
    let fields_type = fields_shape();

    quote!(#variant_type {
        name: #variant_name,
        fields: #fields_type::Unit,
    })
}

fn derive_unnamed_variant(variant_name: impl AsRef<str>, fields_unnamed: &FieldsUnnamed) -> proc_macro2::TokenStream {
    let variant_name = variant_name.as_ref();
    let variant_type = variant_shape();
    let fields_type = fields_shape();
    let has_shape = has_shape();

    if fields_unnamed.unnamed.len() == 1 {
        let ty = &fields_unnamed.unnamed[0].ty;
        return quote! {
            #variant_type {
                name: #variant_name,
                fields: #fields_type::NewType(&<#ty as #has_shape>::SHAPE),  // was SCHEMA
            }
        }
    }

    let fields = fields_unnamed.unnamed.iter().map(|f| {
        let ty = &f.ty;
        quote! { <#ty as #has_shape>::SHAPE }  // was SCHEMA
    });
    quote! {
        #variant_type {
            name: #variant_name,
            fields: #fields_type::Tuple(&[#(#fields),*]),
        }
    }
}

fn derive_named_variant(variant_name: impl AsRef<str>, fields_named: &FieldsNamed) -> proc_macro2::TokenStream {
    let variant_name = variant_name.as_ref();
    let variant_type = variant_shape();
    let fields_type = fields_shape();
    let has_shape = has_shape();
    let named_field_type = named_field();

    let fields = fields_named.named.iter().map(|f| {
        let name = f.ident.as_ref().unwrap().to_string();
        let ty = &f.ty;
        quote! {
            #named_field_type { name: #name, shape: <#ty as #has_shape>::SHAPE }  // was schema:, SCHEMA
        }
    });

    quote! {
        #variant_type {
            name: #variant_name,
            fields: #fields_type::Named(&[#(#fields),*]),
        }
    }
}

fn derive_enum(input: &DeriveInput, enum_definition: &DataEnum) -> DeriveResult {
    let name_ident = &input.ident;
    let name_string = name_ident.to_string();
    let shape_type = shape_type();
    let enum_shape_type = enum_shape();
    let variant_type = variant_shape();

    let variants = enum_definition.variants.iter().map(|variant| {
        let variant_name = variant.ident.to_string();
        match &variant.fields {
            Fields::Unit => derive_unit_variant(&variant_name),
            Fields::Unnamed(fields) => derive_unnamed_variant(&variant_name, fields),
            Fields::Named(fields) => derive_named_variant(&variant_name, fields),
        }
    });

    Ok(wrap_with_shape(name_ident, quote!({
        static VARIANTS: &[#variant_type] = &[#(#variants),*];  // was hardcoded path
        static ENUM_SHAPE: #enum_shape_type = #enum_shape_type {
            name: #name_string,
            variants: VARIANTS,
        };
        #shape_type::Enum(&ENUM_SHAPE)
    })))
}

fn derive_shape_inner(input: DeriveInput) -> DeriveResult {
    match &input.data {
        syn::Data::Struct(data) => derive_struct(&input, data),
        syn::Data::Enum(data) => derive_enum(&input, data),
        syn::Data::Union(_) => Err(syn::Error::new_spanned(
            &input.ident,
            "Shape cannot be derived for unions",
        )),
    }
}

#[proc_macro_derive(Shape)]
pub fn derive_shape(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match derive_shape_inner(input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

#[cfg(test)]
mod runner;