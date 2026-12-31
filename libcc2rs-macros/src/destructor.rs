// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

pub fn expand(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let mut destroyed = Vec::new();
    if let syn::Data::Struct(data) = &input.data {
        destroyed.extend(
            data.fields
                .members()
                .zip(&data.fields)
                .filter(|(_, field)| {
                    // A union doesn't destroy its members.
                    !crate::record::is_bit_field(field) && !crate::record::is_object(field)
                })
                .map(|(member, _)| member),
        );
    }
    destroyed.reverse();
    let virtual_delete = input
        .attrs
        .iter()
        .any(|attr| attr.path().is_ident("virtual_delete"));
    let delete = match (virtual_delete, is_unsafe) {
        (false, _) => quote!(),
        (true, true) => quote! {
            unsafe fn delete_object(this: *mut Self) {
                unsafe { Self::delete_virtual(this) }
            }
        },
        (true, false) => quote! {
            fn delete_object(this: ::libcc2rs::Ptr<Self>) {
                Self::delete_virtual(this)
            }
        },
    };
    // The other members are destroyed even if the destructor of one throws.
    let throws = input
        .attrs
        .iter()
        .any(|attr| attr.path().is_ident("throwing_destructor"));
    let members: Vec<_> = destroyed
        .iter()
        .map(|member| {
            if is_unsafe {
                quote!(unsafe { ::libcc2rs::DestructibleUnsafe::destroy(::libcc2rs::ReferenceBinding::bind_lvalue(&raw mut (*this.as_ptr()).#member)) };)
            } else {
                quote!(::libcc2rs::Destructible::destroy(::libcc2rs::ReferenceBinding::bind_lvalue(::libcc2rs::field_ptr!(this.as_pointer(), #member)));)
            }
        })
        .collect();
    let members = if throws {
        let guarded = members.iter().rev();
        quote!(#(let _member = ::libcc2rs::ScopeGuard::new(|| { #guarded });)*)
    } else {
        quote!(#(#members)*)
    };
    let destroy = if is_unsafe {
        quote! {
            impl #impl_generics ::libcc2rs::DestructibleUnsafe for #name #ty_generics #where_clause {
                unsafe fn destroy(this: ::libcc2rs::LvalueRefUnsafe<Self>) {
                    #members
                }
                #delete
            }
        }
    } else {
        let this = if destroyed.is_empty() {
            quote!(_)
        } else {
            quote!(this)
        };
        quote! {
            impl #impl_generics ::libcc2rs::Destructible for #name #ty_generics #where_clause {
                fn destroy(#this: ::libcc2rs::LvalueRef<Self>) {
                    #members
                }
                #delete
            }
        }
    };
    destroy.into()
}

pub fn expand_trivially_destructible(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let tr = if is_unsafe {
        quote!(::libcc2rs::TriviallyDestructibleUnsafe)
    } else {
        quote!(::libcc2rs::TriviallyDestructible)
    };
    quote!(impl #impl_generics #tr for #name #ty_generics #where_clause {}).into()
}
