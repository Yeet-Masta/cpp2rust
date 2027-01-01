// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::punctuated::Punctuated;
use syn::{
    Attribute, Data, DeriveInput, Expr, Field, Fields, Ident, Token, Type, parse_macro_input,
};

fn attr_arg(attrs: &[Attribute], name: &str) -> Option<Expr> {
    attrs
        .iter()
        .find(|attr| attr.path().is_ident(name))
        .map(|attr| attr.parse_args().unwrap())
}

fn byte_size(attrs: &[Attribute]) -> Option<Expr> {
    attr_arg(attrs, "byte_size")
}

// The size of a field, which is the byte size of its type unless given.
fn size_of_field(size: &Option<Expr>, ty: &Type) -> TokenStream2 {
    match size {
        Some(size) => quote! { #size },
        None => quote! { <#ty as ::libcc2rs::ByteRepr>::byte_size() },
    }
}

// The lengths of a field that is an array.
fn array_lens(field: &Field) -> TokenStream2 {
    let lens = crate::initialization::array_lens(field);
    if lens.is_empty() {
        quote! { &[] }
    } else {
        quote! { const { &[#(#lens as usize),*] as &[usize] } }
    }
}

// Where the bytes of a field are.
pub fn field_bytes(name: &Ident, field: &Field) -> TokenStream2 {
    let offset = crate::record::offset(name, field);
    let size = size_of_field(&byte_size(&field.attrs), &field.ty);
    let lens = array_lens(field);
    quote! { ::libcc2rs::FieldBytes { offset: #offset, size: #size, lens: #lens } }
}

// Whether the bytes of the struct can be accessed.
pub fn has_bytes(attrs: &[Attribute]) -> bool {
    byte_size(attrs).is_some() && !attrs.iter().any(|attr| attr.path().is_ident("no_bytes"))
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    // There are no pointers to the fields.
    Bytes,
    Record,
    // A Record with a zero-initialized value.
    Object,
}

pub fn expand(input: TokenStream, kind: Kind) -> TokenStream {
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

    let searches = (kind != Kind::Bytes).then(|| crate::record::searches(&input));
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let size = byte_size(&input.attrs);
    assert!(
        size.is_some() || kind == Kind::Record,
        "struct `{name}` has no #[byte_size(...)]"
    );
    let byte_size_fn = size.as_ref().map(|size| {
        quote! {
            #[inline]
            fn byte_size() -> usize {
                #size
            }
        }
    });
    if !has_bytes(&input.attrs) {
        return quote! {
            impl #impl_generics ::libcc2rs::ByteRepr for #name #ty_generics #where_clause {
                #byte_size_fn
                #searches
            }
        }
        .into();
    }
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
        .filter(|field| !crate::record::is_scalar(&field.ty))
        .map(|field| {
            let ty = &field.ty;
            if crate::record::is_object(field) {
                quote! { true }
            } else {
                quote! { <#ty as ::libcc2rs::ByteRepr>::IS_OBJECT }
            }
        });
    let object = (kind == Kind::Object).then(|| {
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
        let size = byte_size(&field.attrs);
        let is_array = !crate::initialization::array_lens(field).is_empty();
        from_bytes.push(match &size {
            None if !is_array => {
                quote! { #ident: ::libcc2rs::__field::read_bytes(buf, #offset), }
            }
            _ => {
                let size = size_of_field(&size, ty);
                let lens = array_lens(field);
                quote! {
                    #ident: ::libcc2rs::__field::read_sized_bytes(buf, #offset, #size, #lens),
                }
            }
        });
        let size = size_of_field(&size, ty);
        to_bytes.push(quote! {
            ::libcc2rs::__field::write_bytes(&self.#ident, buf, #offset, #size);
        });
        assign_bytes.push(quote! {
            ::libcc2rs::__field::assign_bytes(&mut self.#ident, buf, #offset, #size);
        });
        if is_array {
            let bytes = field_bytes(name, field);
            arrays.push(quote! {
                if offset == #offset {
                    return ::core::option::Option::Some(#bytes);
                }
            });
        }
    }
    let array_at = (!arrays.is_empty()).then(|| {
        quote! {
            fn array_at(offset: usize) -> ::core::option::Option<::libcc2rs::FieldBytes> {
                #(#arrays)*
                ::core::option::Option::None
            }
        }
    });

    // Keeps the lengths of the arrays in the fields, which the bytes of rows
    // don't give.
    let assign_bytes = (!assign_bytes.is_empty()).then(|| {
        quote! {
            fn assign_bytes(&mut self, buf: &[u8]) {
                #(#assign_bytes)*
            }
        }
    });
    quote! {
        impl #impl_generics ::libcc2rs::ByteRepr for #name #ty_generics #where_clause {
            #byte_size_fn

            #align

            #object

            #searches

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


            #array_at

            #assign_bytes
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
