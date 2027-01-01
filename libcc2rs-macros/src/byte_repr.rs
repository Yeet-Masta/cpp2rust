// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use quote::quote;
use syn::punctuated::Punctuated;
use syn::{Attribute, Data, DeriveInput, Expr, Fields, Token, parse_macro_input};

fn attr_arg(attrs: &[Attribute], name: &str) -> Option<Expr> {
    attrs
        .iter()
        .find(|attr| attr.path().is_ident(name))
        .map(|attr| attr.parse_args().unwrap())
}

fn byte_size(attrs: &[Attribute]) -> Option<Expr> {
    attr_arg(attrs, "byte_size")
}

// Records also have a zero-initialized value.
pub fn expand(input: TokenStream, is_record: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let Data::Struct(data) = &input.data else {
        panic!("derive(ByteRepr) is only supported on structs, `{name}` is not one");
    };
    let fields = match &data.fields {
        Fields::Named(fields) => fields.named.iter().collect(),
        Fields::Unit => Vec::new(),
        Fields::Unnamed(_) => {
            panic!("derive(ByteRepr) is not supported on tuple structs, `{name}` is one")
        }
    };

    let size = byte_size(&input.attrs)
        .unwrap_or_else(|| panic!("struct `{name}` has no #[byte_size(...)]"));
    // Only over-aligned structs give their alignment.
    let align = attr_arg(&input.attrs, "byte_align").map(|align| {
        quote! {
            fn byte_align() -> usize {
                #align
            }
        }
    });

    // Whether a field has no bytes.
    let is_object = fields
        .iter()
        .filter(|field| !crate::record::is_bit_field(field))
        .map(|field| {
            let ty = &field.ty;
            if crate::record::is_object(field) {
                quote! { true }
            } else {
                quote! { <#ty as ::libcc2rs::ByteRepr>::IS_OBJECT }
            }
        });
    let object = is_record.then(|| {
        quote! {
            const IS_OBJECT: bool = false #(|| #is_object)*;

            fn zero_object(_size: usize) -> Self {
                ::libcc2rs::ZeroInitialization::zero_init()
            }

            fn as_root(
                value: ::std::rc::Weak<::core::cell::RefCell<Self>>,
            ) -> ::core::option::Option<::std::rc::Weak<dyn ::libcc2rs::Root>> {
                ::core::option::Option::Some(value)
            }
        }
    });

    let mut to_bytes = Vec::new();
    let mut from_bytes = Vec::new();
    let mut assign_bytes = Vec::new();
    let mut field_bytes = Vec::new();
    let mut arrays = Vec::new();
    for field in &fields {
        let ident = &field.ident;
        let ty = &field.ty;
        // The position in the struct, and the number, of the bits of a
        // bit-field.
        if let Some(attr) = field.attrs.iter().find(|attr| attr.path().is_ident("bits")) {
            let args = attr
                .parse_args_with(Punctuated::<Expr, Token![,]>::parse_terminated)
                .unwrap();
            let read = quote! { ::libcc2rs::BitStorage::bits::<#ty>(buf, #args) };
            to_bytes.push(quote! {
                ::libcc2rs::BitStorage::set_bits::<#ty>(buf, #args, self.#ident);
            });
            from_bytes.push(quote! { #ident: #read, });
            assign_bytes.push(quote! { self.#ident = #read; });
            continue;
        }
        if crate::record::is_object(field) {
            let zero = crate::initialization::zero_init(field);
            from_bytes.push(quote! { #ident: #zero, });
            continue;
        }
        // The bytes of any other field are at its offset, and span the byte
        // size of its type, unless given by its byte_size attribute.
        let offset = crate::record::offset(name, field);
        let size = byte_size(&field.attrs)
            .map(|size| quote! { #size })
            .unwrap_or_else(|| quote! { <#ty as ::libcc2rs::ByteRepr>::byte_size() });
        let range = quote! { (#offset)..(#offset) + #size };
        to_bytes.push(quote! {
            ::libcc2rs::ByteRepr::to_bytes(&self.#ident, &mut buf[#range]);
        });
        let field_name = ident.as_ref().unwrap().to_string();
        let lens = crate::initialization::array_lens(field);
        let is_array = !lens.is_empty();
        let lens = quote! { const { &[#(#lens as usize),*] as &[usize] } };
        let bytes = quote! {
            ::libcc2rs::FieldBytes { offset: #offset, size: #size, lens: #lens }
        };
        field_bytes.push(quote! { #field_name => #bytes, });
        if is_array {
            arrays.push(quote! {
                if offset == #offset {
                    return ::core::option::Option::Some(#bytes);
                }
            });
        }
        from_bytes.push(quote! {
            #ident: <#ty as ::libcc2rs::ByteRepr>::array_from_bytes(&buf[#range], #lens),
        });
        assign_bytes.push(quote! {
            ::libcc2rs::ByteRepr::assign_bytes(&mut self.#ident, &buf[#range]);
        });
    }

    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    quote! {
        impl #impl_generics ::libcc2rs::ByteRepr for #name #ty_generics #where_clause {
            #[inline]
            fn byte_size() -> usize {
                #size
            }

            #align

            #object

            #[allow(unused_variables)]
            fn to_bytes(&self, buf: &mut [u8]) {
                #(#to_bytes)*
            }

            #[allow(unused_variables)]
            fn from_bytes(buf: &[u8]) -> Self {
                Self {
                    #(#from_bytes)*
                }
            }

            fn field_bytes(name: &str) -> ::core::option::Option<::libcc2rs::FieldBytes> {
                ::core::option::Option::Some(match name {
                    #(#field_bytes)*
                    _ => return ::core::option::Option::None,
                })
            }

            #[allow(unused_variables)]
            fn array_at(offset: usize) -> ::core::option::Option<::libcc2rs::FieldBytes> {
                #(#arrays)*
                ::core::option::Option::None
            }

            // Keeps the lengths of the arrays in the fields, which the bytes
            // of rows don't give.
            #[allow(unused_variables)]
            fn assign_bytes(&mut self, buf: &[u8]) {
                #(#assign_bytes)*
            }
        }
    }
    .into()
}

pub fn expand_unsafe(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    quote! {
        impl #impl_generics ::libcc2rs::ByteRepr for #name #ty_generics #where_clause {}
    }
    .into()
}
