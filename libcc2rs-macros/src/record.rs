// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::{
    Data, DeriveInput, Expr, ExprLit, Field, Fields, Ident, Index, Lit, Type, parse_macro_input,
};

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

// The libcc2rs::ActiveMember of a union that has several objects, which says
// where to search first for what may be in more than one of them. It isn't a
// member of the union.
pub fn is_active_member(field: &Field) -> bool {
    field
        .ident
        .as_ref()
        .is_some_and(|ident| ident == "__active")
}

// The value of an expression that is a number.
fn number(expr: &Expr) -> Option<usize> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Int(int), ..
        }) => int.base10_parse().ok(),
        _ => None,
    }
}

fn record_fields(input: &DeriveInput) -> Vec<&Field> {
    let Data::Struct(data) = &input.data else {
        panic!(
            "derive(Record) is only supported on structs, `{}` is not one",
            input.ident
        );
    };
    match &data.fields {
        Fields::Named(fields) => fields
            .named
            .iter()
            .filter(|field| !is_active_member(field))
            .collect(),
        _ => Vec::new(),
    }
}

fn has_active_member(input: &DeriveInput) -> bool {
    matches!(&input.data, Data::Struct(data) if data.fields.iter().any(is_active_member))
}

pub fn expand(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let vis = &input.vis;
    let fields = record_fields(&input);
    let has_bytes = crate::byte_repr::has_bytes(&input.attrs);
    // The struct with a member for each field, and the types of its members.
    let record_fields = format_ident!("__{}_fields", name);
    let marker = format_ident!("__{}_field", name);
    let idents: Vec<_> = fields.iter().map(|field| &field.ident).collect();
    let indices: Vec<_> = (0..fields.len()).map(Index::from).collect();

    let impls = fields.iter().zip(&indices).map(|(field, index)| {
        let ident = &field.ident;
        let ty = &field.ty;
        let (offset, bytes) = if is_bit_field(field) {
            (quote! { panic!("a bit-field has no offset") }, None)
        } else {
            let offset = offset(name, field);
            let bytes = (has_bytes && !is_object(field)).then(|| {
                let bytes = crate::byte_repr::field_bytes(name, field);
                quote! {
                    #[inline]
                    fn bytes() -> ::core::option::Option<::libcc2rs::FieldBytes> {
                        ::core::option::Option::Some(#bytes)
                    }
                }
            });
            (quote! { #offset }, bytes)
        };
        quote! {
            impl ::libcc2rs::Field<#name> for #marker<#index> {
                type Type = #ty;
                const OFFSET: usize = #offset;
                #[inline(always)]
                fn get(s: &#name) -> &#ty {
                    &s.#ident
                }
                #[inline(always)]
                fn get_mut(s: &mut #name) -> &mut #ty {
                    &mut s.#ident
                }
                #bytes
            }
        }
    });
    let markers = (!fields.is_empty()).then(|| {
        quote! {
            #[doc(hidden)]
            #[allow(non_camel_case_types)]
            #[derive(Clone, Copy)]
            #vis struct #marker<const N: usize>;
        }
    });

    quote! {
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        #vis struct #record_fields {
            #(pub #idents: #marker<#indices>,)*
        }

        #markers

        #(#impls)*

        impl ::libcc2rs::Record for #name {
            type Fields = #record_fields;
            const FIELDS: #record_fields = #record_fields { #(#idents: #marker,)* };
        }
    }
    .into()
}

// The methods of ByteRepr that search the fields.
pub fn searches(input: &DeriveInput) -> TokenStream2 {
    let name = &input.ident;
    let fields: Vec<_> = record_fields(input)
        .into_iter()
        // There are no pointers to bit-fields.
        .filter(|field| !is_bit_field(field))
        .map(|field| (field, offset(name, field)))
        .collect();
    if fields.is_empty() {
        return quote! {};
    }
    // The field that contains a byte is one that starts before it, usually
    // the last one, as fields are usually declared in the order of their
    // offsets.
    let search_locate = |field: &Field, start: &Expr| {
        let ident = &field.ident;
        quote! {
            if let field @ ::core::option::Option::Some(_) =
                ::libcc2rs::__field::locate(&self.#ident, #start, offset, ty)
            {
                return field;
            }
        }
    };
    let locate = search_fields(&fields, &search_locate);
    let search_locate_mut = |field: &Field, start: &Expr| {
        let ident = &field.ident;
        quote! {
            if let field @ ::core::option::Option::Some(_) =
                ::libcc2rs::__field::locate_mut(&mut self.#ident, #start, offset, ty)
            {
                return field;
            }
        }
    };
    let locate_mut = search_fields(&fields, &search_locate_mut);
    let search_len_at = |field: &Field, start: &Expr| {
        let ident = &field.ident;
        quote! {
            if let len @ ::core::option::Option::Some(_) =
                ::libcc2rs::__field::len_at(&self.#ident, #start, offset)
            {
                return len;
            }
        }
    };
    // The object in use of a union that has several.
    let in_active = |search: &dyn Fn(&Field, &Expr) -> TokenStream2| {
        has_active_member(input).then(|| {
            let objects = fields.iter().filter(|(field, _)| is_object(field));
            let searches = objects.zip(1u8..).map(|((field, start), index)| {
                let search = search(field, start);
                quote! { #index => { #search } }
            });
            quote! {
                match self.__active.get() {
                    #(#searches)*
                    _ => {}
                }
            }
        })
    };
    let locate_active = in_active(&search_locate);
    // Found first, as a borrow that may be returned lasts until the end.
    let locate_active_mut = in_active(&|field, start| {
        let ident = &field.ident;
        quote! {
            if ::libcc2rs::__field::locate(&self.#ident, #start, offset, ty).is_some() {
                return ::libcc2rs::__field::locate_mut(&mut self.#ident, #start, offset, ty);
            }
        }
    });
    let len_at_active = in_active(&search_len_at);
    let with_arrays: Vec<_> = fields
        .iter()
        .filter(|(field, _)| may_have_array(&field.ty))
        .cloned()
        .collect();
    let len_at = (!with_arrays.is_empty()).then(|| {
        let searches = search_fields(&with_arrays, &search_len_at);
        quote! {
            fn len_at(&self, offset: usize) -> ::core::option::Option<usize> {
                #len_at_active
                #searches
                ::core::option::Option::None
            }
        }
    });
    quote! {
        #[inline(always)]
        fn locate(
            &self,
            offset: usize,
            ty: ::std::any::TypeId,
        ) -> ::core::option::Option<&dyn ::std::any::Any> {
            if offset == 0 && ty == ::std::any::TypeId::of::<Self>() {
                return ::core::option::Option::Some(self);
            }
            #locate_active
            #locate
            ::core::option::Option::None
        }

        #[inline(always)]
        fn locate_mut(
            &mut self,
            offset: usize,
            ty: ::std::any::TypeId,
        ) -> ::core::option::Option<&mut dyn ::std::any::Any> {
            if offset == 0 && ty == ::std::any::TypeId::of::<Self>() {
                return ::core::option::Option::Some(self);
            }
            #locate_active_mut
            #locate_mut
            ::core::option::Option::None
        }

        #len_at
    }
}

// Whether a value of the type may be an array or a vector, or have one in it.
fn may_have_array(ty: &Type) -> bool {
    // Ptr without arguments may be a class.
    let is_pointer = matches!(ty, Type::Path(path)
    if path.path.segments.last().is_some_and(|segment| {
        segment.ident == "Ptr" && !segment.arguments.is_empty()
    }));
    !is_pointer && !is_scalar(ty)
}

// Whether the type is a number or bool.
pub fn is_scalar(ty: &Type) -> bool {
    let Type::Path(path) = ty else {
        return false;
    };
    let Some(ident) = path.path.get_ident() else {
        return false;
    };
    [
        "bool", "i8", "u8", "i16", "u16", "i32", "u32", "i64", "u64", "i128", "u128", "isize",
        "usize", "f32", "f64",
    ]
    .iter()
    .any(|scalar| ident == scalar)
}

// The searches of `fields`, from the last one to the first one, for the field
// that contains byte `offset`. Those in the second half of the fields are
// skipped if all of them start after the byte, which is checked against the
// smallest of their offsets, so the fields can be in any order.
fn search_fields(
    fields: &[(&Field, Expr)],
    search: &dyn Fn(&Field, &Expr) -> TokenStream2,
) -> TokenStream2 {
    if fields.len() <= 4 {
        let searches = fields
            .iter()
            .rev()
            .map(|(field, start)| search(field, start));
        return quote! { #(#searches)* };
    }
    let (first, second) = fields.split_at(fields.len() / 2);
    let starts: Vec<_> = second.iter().map(|(_, start)| start).collect();
    let min = match starts.iter().map(|start| number(start)).collect() {
        Some::<Vec<_>>(starts) => {
            let min = starts.into_iter().min().unwrap();
            quote! { #min }
        }
        None => quote! { const { ::libcc2rs::__field::min_offset(&[#(#starts),*]) } },
    };
    let first = search_fields(first, search);
    let second = search_fields(second, search);
    quote! {
        if offset >= #min {
            #second
        }
        #first
    }
}
