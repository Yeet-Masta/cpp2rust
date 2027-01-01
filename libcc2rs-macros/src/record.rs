// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Expr, Field, Fields, Ident, parse_macro_input};

// The byte offset of `field` of struct `name`, given by its offset attribute.
pub fn offset(name: &Ident, field: &Field) -> Expr {
    let ident = field.ident.as_ref().unwrap();
    field
        .attrs
        .iter()
        .find(|attr| attr.path().is_ident("offset"))
        .unwrap_or_else(|| panic!("field `{name}::{ident}` has no #[offset(...)]"))
        .parse_args()
        .unwrap()
}

// Bit-fields have the position of their bits.
pub fn is_bit_field(field: &Field) -> bool {
    field.attrs.iter().any(|attr| attr.path().is_ident("bits"))
}

// The members of a union that are objects have a field each, whose value is not
// in the bytes of the union.
pub fn is_object(field: &Field) -> bool {
    field
        .attrs
        .iter()
        .any(|attr| attr.path().is_ident("object"))
}

pub fn expand(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let vis = &input.vis;
    let Data::Struct(data) = &input.data else {
        panic!("derive(Record) is only supported on structs, `{name}` is not one");
    };
    let fields: Vec<_> = match &data.fields {
        Fields::Named(fields) => fields
            .named
            .iter()
            // There are no pointers to bit-fields.
            .filter(|field| !is_bit_field(field))
            .collect(),
        _ => Vec::new(),
    };
    // The struct with a member for each field, and the types of its members.
    let record_fields = format_ident!("__{}_fields", name);
    let (idents, types, values): (Vec<_>, Vec<_>, Vec<_>) = fields
        .iter()
        .map(|field| (field.ident.clone().unwrap(), &field.ty, offset(name, field)))
        .collect();
    let markers: Vec<_> = (0..idents.len())
        .map(|i| format_ident!("__{}_field_{}", name, i))
        .collect();

    // The field that contains a byte is one that starts before it, usually
    // the last one, as fields are usually declared in the order of their
    // offsets.
    let locate = search_fields(&idents, &|ident| {
        quote! {
            if offset >= ::libcc2rs::offset_of_field!(Self, #ident) {
                if let ::core::option::Option::Some(field) = ::libcc2rs::__locate_field!(
                    &self.#ident, offset - ::libcc2rs::offset_of_field!(Self, #ident), ty) {
                    return ::core::option::Option::Some(field);
                }
            }
        }
    });
    let locate_mut = search_fields(&idents, &|ident| {
        quote! {
            if offset >= ::libcc2rs::offset_of_field!(Self, #ident) {
                if let ::core::option::Option::Some(field) = ::libcc2rs::__locate_field_mut!(
                    &mut self.#ident, offset - ::libcc2rs::offset_of_field!(Self, #ident), ty) {
                    return ::core::option::Option::Some(field);
                }
            }
        }
    });
    let len_at = search_fields(&idents, &|ident| {
        quote! {
            if offset >= ::libcc2rs::offset_of_field!(Self, #ident) {
                if let ::core::option::Option::Some(len) = ::libcc2rs::__len_field!(
                    &self.#ident, offset - ::libcc2rs::offset_of_field!(Self, #ident)) {
                    return ::core::option::Option::Some(len);
                }
            }
        }
    });

    quote! {
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        #vis struct #record_fields {
            #(pub #idents: #markers,)*
        }

        #(
            #[doc(hidden)]
            #[allow(non_camel_case_types)]
            #[derive(Clone, Copy)]
            #vis struct #markers;

            impl ::libcc2rs::Field<#name> for #markers {
                type Type = #types;
                const OFFSET: usize = #values;
                #[inline(always)]
                fn get(s: &#name) -> &#types {
                    &s.#idents
                }
                #[inline(always)]
                fn get_mut(s: &mut #name) -> &mut #types {
                    &mut s.#idents
                }
            }
        )*

        impl ::libcc2rs::Record for #name {
            type Fields = #record_fields;
            const FIELDS: #record_fields = #record_fields { #(#idents: #markers,)* };

            #[allow(unused_comparisons)]
            #[inline(always)]
            fn locate(
                &self,
                offset: usize,
                ty: ::std::any::TypeId,
            ) -> ::core::option::Option<&dyn ::std::any::Any> {
                if offset == 0 && ty == ::std::any::TypeId::of::<Self>() {
                    return ::core::option::Option::Some(self);
                }
                #locate
                ::core::option::Option::None
            }

            #[allow(unused_comparisons)]
            #[inline(always)]
            fn locate_mut(
                &mut self,
                offset: usize,
                ty: ::std::any::TypeId,
            ) -> ::core::option::Option<&mut dyn ::std::any::Any> {
                if offset == 0 && ty == ::std::any::TypeId::of::<Self>() {
                    return ::core::option::Option::Some(self);
                }
                #locate_mut
                ::core::option::Option::None
            }

            #[allow(unused_comparisons)]
            fn len_at(&self, offset: usize) -> ::core::option::Option<usize> {
                #len_at
                ::core::option::Option::None
            }
        }
    }
    .into()
}

// The searches of `fields`, from the last one to the first one, for the field
// that contains byte `offset`. Those in the second half of the fields are
// skipped if all of them start after the byte, which is checked against the
// smallest of their offsets, so the fields can be in any order.
fn search_fields(
    fields: &[Ident],
    search: &dyn Fn(&Ident) -> proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    if fields.len() <= 4 {
        let searches = fields.iter().rev().map(search);
        return quote! { #(#searches)* };
    }
    let (first, second) = fields.split_at(fields.len() / 2);
    let starts = second
        .iter()
        .map(|ident| quote! { ::libcc2rs::offset_of_field!(Self, #ident) });
    let first = search_fields(first, search);
    let second = search_fields(second, search);
    quote! {
        if offset >= const { ::libcc2rs::__field::min_offset(&[#(#starts),*]) } {
            #second
        }
        #first
    }
}
