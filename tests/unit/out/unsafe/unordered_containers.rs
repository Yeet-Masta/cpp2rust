#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_int_ {
    __empty: u8,
}
impl std_equal_to_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) == (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: u8,
}
impl std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return (&(*a)) == (&(*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_P_ {
    __empty: u8,
}
impl std_equal_to_P_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<P>>,
        b: LvalueRef<Const<P>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_P_);
        let a = (a.as_ptr() as *const P);
        let b = (b.as_ptr() as *const P);
        return P::operator_eq(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_double_ {
    __empty: u8,
}
impl std_equal_to_double_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<f64>>,
        b: LvalueRef<Const<f64>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_double_);
        let a = (a.as_ptr() as *const f64);
        let b = (b.as_ptr() as *const f64);
        return ((*a) == (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_int_ {
    __empty: u8,
}
impl std_hash_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = (this.as_ptr() as *const std_hash_int_);
        return (value as usize);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_double_ {
    __empty: u8,
}
impl std_hash_double_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut value: f64) -> usize {
        let this = (this.as_ptr() as *const std_hash_double_);
        return if ((value) != (0_f64)) {
            ({
                let _bytes: *const u8 = ((&mut value as *mut f64) as *const u8);
                let _size: usize = ::std::mem::size_of::<f64>();
                __cpp2rust_hash_bytes_0(_bytes, _size, (3339675911_u64 as usize))
            })
        } else {
            0_usize
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_shift_mix_1(mut value: usize) -> usize {
    return ((value) ^ ((value) >> (47)));
}
pub unsafe fn __cpp2rust_hash_bytes_0(
    mut bytes: *const u8,
    mut size: usize,
    mut seed: usize,
) -> usize {
    let mul: usize = (14313749767032793493_u64 as usize);
    let mut hash: usize = ((seed) ^ ((size).wrapping_mul(mul)));
    let mut i: usize = 0_usize;
    'loop_: while (((i).wrapping_add(8_usize)) <= (size)) {
        'for_body: {
            let mut word: usize = 0_usize;
            {
                let mut j: usize = 8_usize;
                'loop_: while ((j) > (0_usize)) {
                    'for_body: {
                        word = (((word) << (8))
                            | ((*bytes
                                .offset((((i).wrapping_add(j)).wrapping_sub(1_usize)) as isize))
                                as usize));
                    }
                    j.prefix_dec();
                }
            }
            hash ^= (__cpp2rust_shift_mix_1((word).wrapping_mul(mul))).wrapping_mul(mul);
            hash = (hash).wrapping_mul(mul);
        }
        i = (i).wrapping_add(8_usize);
    }
    if ((i) < (size)) {
        let mut word: usize = 0_usize;
        {
            let mut j: usize = size;
            'loop_: while ((j) > (i)) {
                'for_body: {
                    word = (((word) << (8))
                        | ((*bytes.offset(((j).wrapping_sub(1_usize)) as isize)) as usize));
                }
                j.prefix_dec();
            }
        }
        hash ^= word;
        hash = (hash).wrapping_mul(mul);
    }
    hash = (__cpp2rust_shift_mix_1(hash)).wrapping_mul(mul);
    return __cpp2rust_shift_mix_1(hash);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_set_int_ {
    pub unsafe fn key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const i32);
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    __empty: u8,
}
impl std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn key(
        value: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = (value.as_ptr() as *const Vec<libc::c_char>);
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_double_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_set_double_ {
    pub unsafe fn key(value: LvalueRef<Const<f64>>) -> LvalueRef<Const<f64>> {
        let value = (value.as_ptr() as *const f64);
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub unsafe fn key ( value: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let value = (value.as_ptr() as *const (Vec<libc::c_char>, i32) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    __empty: u8,
}
impl
    std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub unsafe fn key(value: LvalueRef<Const<(P, Vec<libc::c_char>)>>) -> LvalueRef<Const<P>> {
        let value = (value.as_ptr() as *const (P, Vec<libc::c_char>));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__
{
    pub __node_: *mut std___cpp2rust_hash_node_std_pair_const_int__int__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ ); let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub __node_ : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ); let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_ {
    pub __node_: *mut std___cpp2rust_hash_node_int_,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_>,
    ) {
        let other =
            (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_);
        (&raw mut (*this).__node_).write((*other).__node_);
        (*other).__node_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_>,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_);
        let other =
            (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_);
        let mut node: *mut std___cpp2rust_hash_node_int_ = (*other).__node_;
        (*other).__node_ = std::ptr::null_mut();
        {
            let __p = (*this).__node_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).__node_ = node;
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_);
        {
            let __p = (*this).__node_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_ {
                __node_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __node_ : *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let mut node : *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __node_ : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); let mut node : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_ {
    pub __node_: *mut std___cpp2rust_hash_node_double_,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_>,
    ) {
        let other = (other.as_ptr()
            as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_);
        (&raw mut (*this).__node_).write((*other).__node_);
        (*other).__node_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_>,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_> {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_);
        let other = (other.as_ptr()
            as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_);
        let mut node: *mut std___cpp2rust_hash_node_double_ = (*other).__node_;
        (*other).__node_ = std::ptr::null_mut();
        {
            let __p = (*this).__node_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).__node_ = node;
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_);
        {
            let __p = (*this).__node_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_ {
                __node_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___ { pub position : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__
{
    pub position: std___cpp2rust_hash_iterator_int__true_,
    pub inserted: bool,
    pub node: std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_,
}
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__ { position : <std___cpp2rust_hash_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { position : <std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub position : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____ { position : <std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_double__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__
{
    pub position: std___cpp2rust_hash_iterator_double__true_,
    pub inserted: bool,
    pub node: std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_,
}
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_double__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_double__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_double__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_double__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_double__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__ { position : <std___cpp2rust_hash_iterator_double__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_link {
    pub next: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_link {
                next: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<(i32, i32)>) {
        let args = (args.as_ptr() as *mut (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args_0: RvalueRef<i32>, args_1: RvalueRef<i32>) {
        let args_0 = (args_0.as_ptr() as *mut i32);
        let args_1 = (args_1.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write(((*args_0), (*args_1)));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_2_4(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let key = (key.as_ptr() as *mut i32);
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write((*args));
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (i32, i32),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_int__int__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_hash_node_std_pair_const_int__int__,
    ) -> *mut std___cpp2rust_hash_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link)
    }
}
impl Downcast<std___cpp2rust_hash_node_std_pair_const_int__int__> for std___cpp2rust_hash_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_hash_link,
    ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_hash_node_std_pair_const_int__int__,
            __base
        ) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__)
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, i32) >, ) { let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1_2(this: *mut Self, args_0: *const [ libc::c_char ; 2] , args_1: RvalueRef<i32 >, ) { let args_1 = (args_1.as_ptr() as *mut i32 ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); (&raw mut (*this).value).write((({ let mut __tmp_0 = { ( * args_0 ) .as_ptr()  }; std::slice::from_raw_parts((__tmp_0 ), (0..).take_while(|&i| *(__tmp_0 ).add(i) != 0).count() + 1).to_vec() } ), (( * args_1 ) )) ); } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1_3(this: *mut Self, args: LvalueRef<(Vec<libc::c_char>, i32) >, ) { let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_2_4(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<libc::c_char> >, ) { let key = (key.as_ptr() as *mut Vec<libc::c_char> ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); { (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace((&mut ( * key ) ), vec![0]) ) ;
(&raw mut (*&raw mut (*this).value).1).write(0_i32 ) ;
} ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (Vec<libc::c_char>, i32),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { unsafe fn upcast(__p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) -> *mut std___cpp2rust_hash_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link ) } }
impl Downcast<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__> for std___cpp2rust_hash_link { unsafe fn downcast(__p: *mut std___cpp2rust_hash_link ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  { (derived_ptr!(__p, std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).code).write(( * _a0 ) . code ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_hash_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = (args.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write((*args));
    }
}
impl std___cpp2rust_hash_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<i32>) {
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write((*args));
    }
}
impl std___cpp2rust_hash_node_int_ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: LvalueRef<i32>) {
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write((*args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_node_int_ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: i32,
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_int_ {
    unsafe fn upcast(__p: *mut std___cpp2rust_hash_node_int_) -> *mut std___cpp2rust_hash_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link)
    }
}
impl Downcast<std___cpp2rust_hash_node_int_> for std___cpp2rust_hash_link {
    unsafe fn downcast(__p: *mut std___cpp2rust_hash_link) -> *mut std___cpp2rust_hash_node_int_ {
        (derived_ptr!(__p, std___cpp2rust_hash_node_int_, __base)
            as *mut std___cpp2rust_hash_node_int_)
    }
}
impl std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1_1(this: *mut Self, args_0: RvalueRef<P >, args_1: *const [ libc::c_char ; 2] , ) { let args_0 = (args_0.as_ptr() as *mut P ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); (&raw mut (*this).value).write(((( * args_0 ) ), ({ let mut __tmp_1 = { ( * args_1 ) .as_ptr()  }; std::slice::from_raw_parts((__tmp_1 ), (0..).take_while(|&i| *(__tmp_1 ).add(i) != 0).count() + 1).to_vec() } )) ); } }
impl std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(P, Vec<libc::c_char>) >, ) { let args = (args.as_ptr() as *mut (P, Vec<libc::c_char>) ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_2_3(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<P >, ) { let key = (key.as_ptr() as *mut P ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); { (&raw mut (*&raw mut (*this).value).0).write(( * key ) ) ;
(&raw mut (*&raw mut (*this).value).1).write(vec![0] ) ;
} ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (P, Vec<libc::c_char>),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn upcast(__p: *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) -> *mut std___cpp2rust_hash_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link ) } }
impl Downcast<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____> for std___cpp2rust_hash_link { unsafe fn downcast(__p: *mut std___cpp2rust_hash_link ) -> *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____  { (derived_ptr!(__p, std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) } }
impl std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).code).write(( * _a0 ) . code ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<Vec<libc::c_char>>) {
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write(std::mem::replace((&mut (*args)), vec![0]));
    }
}
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Vec<libc::c_char>>) {
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write((*args).clone());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: Vec<libc::c_char>,
}
impl Upcast<std___cpp2rust_hash_link>
    for std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) -> *mut std___cpp2rust_hash_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link)
    }
}
impl Downcast<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_hash_link { unsafe fn downcast(__p: *mut std___cpp2rust_hash_link ) -> *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).code).write((*_a0).code);
        (&raw mut (*this).value).write(std::mem::replace((&mut (*_a0).value), vec![0]));
    }
}
impl std___cpp2rust_hash_node_double_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<f64>>) {
        let args = (args.as_ptr() as *const f64);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write((*args));
    }
}
impl std___cpp2rust_hash_node_double_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<f64>) {
        let args = (args.as_ptr() as *mut f64);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write((*args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_node_double_ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: f64,
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_double_ {
    unsafe fn upcast(__p: *mut std___cpp2rust_hash_node_double_) -> *mut std___cpp2rust_hash_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link)
    }
}
impl Downcast<std___cpp2rust_hash_node_double_> for std___cpp2rust_hash_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_hash_link,
    ) -> *mut std___cpp2rust_hash_node_double_ {
        (derived_ptr!(__p, std___cpp2rust_hash_node_double_, __base)
            as *mut std___cpp2rust_hash_node_double_)
    }
}
pub unsafe fn __cpp2rust_next_bucket_count_2(mut n: usize) -> usize {
    if ((n) < (14_usize)) {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut small_3))[(n)] as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_4))
            [((first).wrapping_add(half))] as usize)
            < (n))
        {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return if ((first)
        < ((::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize))))
    {
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_4))[(first)] as usize)
    } else {
        ((n) | (1_usize))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, i32) {
        let this =
            (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_hash_node_std_pair_const_int__int__,
            __base
        ) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__))
            .value as *mut (i32, i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__int___false_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__int___false_);
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = (*this);
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, i32)>> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___true_);
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__int___true_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__int___true_);
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ = (*this);
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, i32) > { let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, i32) { let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value as *mut (Vec<libc::c_char>, i32) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ ); ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ ); let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ( * this ) ;
;
;
( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *mut (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<(Vec<libc::c_char>, i32) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn default() -> Self { unsafe { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *const (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32) >>; type IteratorCategory = ForwardIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_int__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_int__true_);
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_hash_node_int_, __base)
                as *mut std___cpp2rust_hash_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_int__true_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_int__true_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_int__true_);
        let mut old: std___cpp2rust_hash_iterator_int__true_ = (*this);
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_int__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_int__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(P, Vec<libc::c_char>) > { let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); let mut old : std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = ( * this ) ;
;
;
( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type DifferenceType = isize ; type ValueType = (P, Vec<libc::c_char>) ; type Pointer = *mut (P, Vec<libc::c_char>) ; type Reference = LvalueRef<(P, Vec<libc::c_char>) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn default() -> Self { unsafe { std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { type DifferenceType = isize ; type ValueType = (P, Vec<libc::c_char>) ; type Pointer = *const (P, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(P, Vec<libc::c_char>) >>; type IteratorCategory = ForwardIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<libc::c_char> >> { let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); return LvalueRef ::bind ( & ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ ); let mut old : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = ( * this ) ;
;
;
( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn default() -> Self { unsafe { std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_double__true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_double__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<f64>> {
        let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_double__true_);
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_hash_node_double_, __base)
                as *mut std___cpp2rust_hash_node_double_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_double__true_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_double__true_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_double__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_double__true_);
        let mut old: std___cpp2rust_hash_iterator_double__true_ = (*this);
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_double__true_ {
    type DifferenceType = isize;
    type ValueType = f64;
    type Pointer = *const f64;
    type Reference = LvalueRef<Const<f64>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_double__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_double__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_eq_5(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_6(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ );
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_7(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_int__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_int__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_int__true_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_8(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ );
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_9(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_double__true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_double__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_double__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_double__true_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_10(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___true_);
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_int_,
    equal_: std_equal_to_int_,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, ) { let hash = (hash.as_ptr() as *const std_hash_int_ ); let equal = (equal.as_ptr() as *const std_equal_to_int_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn constructor_4(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_10 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn begin_11 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn end_14 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} pub unsafe fn erase_33 ( this: LvalueRef<Self> , mut position : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let mut next : *mut std___cpp2rust_hash_link = ( * position . __link_ ) . next ;
;
;
{ let __p = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __detach ( LvalueRef::bind(this ) , position . __link_ , ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_34 ( this: LvalueRef<Self> , mut first : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , mut last : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); 'loop_: while ! ( ( { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = & first ; operator_eq_10 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) { { temporary!(__tmp_3: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_2: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut first ).bind_lvalue(), (temporary!(__tmp_2, std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __tmp_2, LvalueRef::bind(temporary!(__tmp_3 = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: erase_33 ( LvalueRef::bind(this ) , first , ) ) )) )).bind_rvalue()).as_ptr() } ;
} return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn erase_35 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut old_size : usize = ( * this ) . size_ ;
;
;
object!(range, ((std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, std___cpp2rust_hash_iterator_std_pair_const_int__int___false_) ), |range| std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: equal_range_45 ( LvalueRef::bind(this ) , range , LvalueRef ::bind ( key ) , ) ); ;
;
( { let _first: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).0 )) ;
__v } ; let _last: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).1 )) ;
__v } ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: erase_34 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
return ( old_size ) . wrapping_sub ( ( * this ) . size_ ) ;
} pub unsafe fn find_41 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, (base_ptr!(( { let _key: *const i32  = key ; let _code: usize  = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} pub unsafe fn find_42 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_2(&raw mut __v, (base_ptr!(( { let _key: *const i32  = key ; let _code: usize  = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} pub unsafe fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let key = (key.as_ptr() as *const i32 ); return std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __count_71_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
} pub unsafe fn equal_range_45 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, std___cpp2rust_hash_iterator_std_pair_const_int__int___false_) , key: LvalueRef<Const<i32 >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut first : *mut std___cpp2rust_hash_link = (base_ptr!(( { let _key: *const i32  = key ; let _code: usize  = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ;
;
;
__return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, first ) ;
__v } ), ({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __after_equal_73_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , first , ) ) ;
__v } )) ) ;
return ;
;
} pub unsafe fn bucket_count ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); return ( * this ) . bucket_count_ ;
} pub unsafe fn rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let mut needed : usize = ( { let _size: usize  = ( ( * this ) . size_ ) . wrapping_add ( 1_usize ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __buckets_for ( LvalueRef::bind(( this ) .cast_const() ) , _size , ) } ) ;
;
;
count = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __next_bucket_count ( LvalueRef::bind(this ) , if ( ( count ) < ( needed ) ) { needed } else { count } , ) ;
if ( ( count ) != ( ( * this ) . bucket_count_ ) ) { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __rehash ( LvalueRef::bind(this ) , count , ) ;
} } pub unsafe fn reserve ( this: LvalueRef<Self> , mut size : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); ( { let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __buckets_for ( LvalueRef::bind(( this ) .cast_const() ) , size , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn __key_of ( mut position : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * ((std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const (i32, i32) ) ) ) , ) ).as_ptr() as *const i32 ) ) ;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
let mut previous : *mut std___cpp2rust_hash_link = ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ;
;
;
'loop_: while ( ( ( * previous ) . next ) != ( link ) ) { previous = ( * previous ) . next ;
} let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut next_bucket : usize = if ! ( ( next ).is_null() ) { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( next ) .cast_const() , ) } else { bucket } ;
;
;
if ( ( next_bucket ) != ( bucket ) ) { ( * ( * this ) . buckets_ . offset ( ( next_bucket ) as isize ) ) = previous ;
} if ( ( ( previous ) == ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) ) ) && ( ( ( ( next ).is_null() ) || ( ( ( next_bucket ) != ( bucket ) ) ) ) ) { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = std::ptr::null_mut() ;
} ( * previous ) . next = next ;
( * link ) . next = std::ptr::null_mut() ;
( * this ) . size_ .prefix_dec() ;
return (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__ ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let mut count : usize = __cpp2rust_next_bucket_count_2 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __buckets_for ( this: LvalueRef<Const<Self>> , mut size : usize , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let mut count : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
let mut buckets : usize = ( count as usize ) ;
;
;
return if ( ( ( buckets as f64 ) ) < ( count ) ) { ( buckets ) . wrapping_add ( 1_usize ) } else { buckets } ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = { let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_int__int__ >::zero_init())); std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_1(__p, LvalueRef::bind(& mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . value )) ;
__p } ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __count_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut link : *mut std___cpp2rust_hash_link = (base_ptr!(( { let _key: *const i32  = key ; let _code: usize  = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { count .prefix_inc() ;
link = ( * link ) . next ;
} return count ;
} unsafe fn __find_72_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} unsafe fn __after_equal_73_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut link : *mut std___cpp2rust_hash_link , ) -> *mut std___cpp2rust_hash_link { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let key = (key.as_ptr() as *const i32 ); 'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { link = ( * link ) . next ;
} return link ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: StringHash,
    equal_: std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<StringHash >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let hash = (hash.as_ptr() as *const StringHash ); let equal = (equal.as_ptr() as *const std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn constructor_4(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_10 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let mut count : usize = __cpp2rust_next_bucket_count_2 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = { let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init())); std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_3(__p, LvalueRef::bind(& mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value )) ;
__p } ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __find_72_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: clear ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_int_,
    equal_: std_equal_to_int_,
}
impl std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ { pub unsafe fn constructor_3(this: *mut Self, values: ParameterObject<CxxInitializerList<i32> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, ) { let values = (values.as_ptr() as *mut CxxInitializerList<i32> ); let hash = (hash.as_ptr() as *const std_hash_int_ ); let equal = (equal.as_ptr() as *const std_equal_to_int_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(this ) , 1_usize , ) ;
{ } ( { let _count: usize  = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(this ) , _count , ) } ) ;
{ ;
let mut __begin0 : *const i32 = (( * values ) ).begin() ;
;
;
let mut __end0 : *const i32 = (( * values ) ).end() ;
;
;
'loop_: for _ in Iterator::new( (& mut __begin0 ).bind_lvalue() , (& mut __end0 ).bind_lvalue_const() ) { let value : *const i32 = & ( * __begin0 ) ;
;
;
{ let mut __v: (std___cpp2rust_hash_iterator_int__true_, bool)  = ZeroInitialization::zero_init(); std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: insert_24 ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( value ) , ) ;
} ;
} } } pub unsafe fn constructor_4(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_10 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); return { let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); return { let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} pub unsafe fn insert_24 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_int__true_, bool) , value: LvalueRef<Const<i32 >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); let value = (value.as_ptr() as *const i32 ); { let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_int_ = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32 ) ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __attach ( LvalueRef::bind(this ) , { let __p: *mut std___cpp2rust_hash_node_int_  = Box::leak(Box::new(<std___cpp2rust_hash_node_int_ >::zero_init())); std___cpp2rust_hash_node_int_::constructor_1_1(__p, LvalueRef::bind(value )) ;
__p } , code , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_25 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_int__true_, bool) , value: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); let value = (value.as_ptr() as *mut i32 ); { let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_int_ = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32 ) ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __attach ( LvalueRef::bind(this ) , { let __p: *mut std___cpp2rust_hash_node_int_  = Box::leak(Box::new(<std___cpp2rust_hash_node_int_ >::zero_init())); std___cpp2rust_hash_node_int_::constructor_1_2(__p, RvalueRef::bind(value )) ;
__p } , code , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn contains ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> bool { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); let key = (key.as_ptr() as *const i32 ); return ! ( ( ( { let _key: *const i32  = key ; let _code: usize  = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( _key ) , _code , ) } ) ).is_null() ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *const std___cpp2rust_hash_node_int_ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *const std___cpp2rust_hash_node_int_ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); let mut count : usize = __cpp2rust_next_bucket_count_2 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_int_ , mut code : usize , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *mut std___cpp2rust_hash_node_int_ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_int_ = { let __p: *mut std___cpp2rust_hash_node_int_  = Box::leak(Box::new(<std___cpp2rust_hash_node_int_ >::zero_init())); std___cpp2rust_hash_node_int_::constructor_1_3(__p, LvalueRef::bind(& mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *mut std___cpp2rust_hash_node_int_ ) ) . value )) ;
__p } ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *mut std___cpp2rust_hash_node_int_ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __find_72_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_int_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_int_ = (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *mut std___cpp2rust_hash_node_int_ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: clear ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_int_,
    equal_: std_equal_to_int_,
}
impl std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ { pub unsafe fn constructor_3(this: *mut Self, values: ParameterObject<CxxInitializerList<i32> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, ) { let values = (values.as_ptr() as *mut CxxInitializerList<i32> ); let hash = (hash.as_ptr() as *const std_hash_int_ ); let equal = (equal.as_ptr() as *const std_equal_to_int_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __reset ( LvalueRef::bind(this ) , 1_usize , ) ;
{ if ( ( buckets ) < ( (( * values ) ).size() ) ) { buckets = (( * values ) ).size() ;
} } ( { let _count: usize  = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __reset ( LvalueRef::bind(this ) , _count , ) } ) ;
{ ;
let mut __begin0 : *const i32 = (( * values ) ).begin() ;
;
;
let mut __end0 : *const i32 = (( * values ) ).end() ;
;
;
'loop_: for _ in Iterator::new( (& mut __begin0 ).bind_lvalue() , (& mut __end0 ).bind_lvalue_const() ) { let value : *const i32 = & ( * __begin0 ) ;
;
;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: insert_24 ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) ;
} } } pub unsafe fn constructor_4(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_10 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); return { let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); return { let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} pub unsafe fn insert_24 ( this: LvalueRef<Self> , value: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let value = (value.as_ptr() as *const i32 ); { return std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __insert_node ( LvalueRef::bind(this ) , { let __p: *mut std___cpp2rust_hash_node_int_  = Box::leak(Box::new(<std___cpp2rust_hash_node_int_ >::zero_init())); std___cpp2rust_hash_node_int_::constructor_1_1(__p, LvalueRef::bind(value )) ;
__p } , ) ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_25 ( this: LvalueRef<Self> , value: RvalueRef<i32 >, ) -> std___cpp2rust_hash_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let value = (value.as_ptr() as *mut i32 ); { return std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __insert_node ( LvalueRef::bind(this ) , { let __p: *mut std___cpp2rust_hash_node_int_  = Box::leak(Box::new(<std___cpp2rust_hash_node_int_ >::zero_init())); std___cpp2rust_hash_node_int_::constructor_1_2(__p, RvalueRef::bind(value )) ;
__p } , ) ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn erase_33 ( this: LvalueRef<Self> , mut position : std___cpp2rust_hash_iterator_int__true_ , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let mut next : *mut std___cpp2rust_hash_link = ( * position . __link_ ) . next ;
;
;
{ let __p = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __detach ( LvalueRef::bind(this ) , position . __link_ , ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
return { let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_34 ( this: LvalueRef<Self> , mut first : std___cpp2rust_hash_iterator_int__true_ , mut last : std___cpp2rust_hash_iterator_int__true_ , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); 'loop_: while ! ( ( { let _a: *const std___cpp2rust_hash_iterator_int__true_  = & first ; operator_eq_7 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) ) { MoveAssignable::move_assign((& mut first ).bind_lvalue(), (& mut (std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: erase_33 ( LvalueRef::bind(this ) , first , ) )).bind_rvalue()).as_ptr() ;
} return { let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn erase_35 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let key = (key.as_ptr() as *const i32 ); let mut old_size : usize = ( * this ) . size_ ;
;
;
object!(range, ((std___cpp2rust_hash_iterator_int__true_, std___cpp2rust_hash_iterator_int__true_) ), |range| std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: equal_range_45 ( LvalueRef::bind(this ) , range , LvalueRef ::bind ( key ) , ) ); ;
;
( { let _first: std___cpp2rust_hash_iterator_int__true_  = (range ).0 ; let _last: std___cpp2rust_hash_iterator_int__true_  = (range ).1 ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: erase_34 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
return ( old_size ) . wrapping_sub ( ( * this ) . size_ ) ;
} pub unsafe fn equal_range_45 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_int__true_, std___cpp2rust_hash_iterator_int__true_) , key: LvalueRef<Const<i32 >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let key = (key.as_ptr() as *const i32 ); let mut first : *mut std___cpp2rust_hash_link = (base_ptr!(( { let _key: *const i32  = key ; let _code: usize  = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __find_72_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ;
;
;
__return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v, first ) ;
__v } ), ({ let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v, std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __after_equal_73_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , first , ) ) ;
__v } )) ) ;
return ;
;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , ) -> *mut std___cpp2rust_hash_node_int_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let mut bucket : usize = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
let mut previous : *mut std___cpp2rust_hash_link = ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ;
;
;
'loop_: while ( ( ( * previous ) . next ) != ( link ) ) { previous = ( * previous ) . next ;
} let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut next_bucket : usize = if ! ( ( next ).is_null() ) { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( next ) .cast_const() , ) } else { bucket } ;
;
;
if ( ( next_bucket ) != ( bucket ) ) { ( * ( * this ) . buckets_ . offset ( ( next_bucket ) as isize ) ) = previous ;
} if ( ( ( previous ) == ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) ) ) && ( ( ( ( next ).is_null() ) || ( ( ( next_bucket ) != ( bucket ) ) ) ) ) { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = std::ptr::null_mut() ;
} ( * previous ) . next = next ;
( * link ) . next = std::ptr::null_mut() ;
( * this ) . size_ .prefix_dec() ;
return (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *mut std___cpp2rust_hash_node_int_ ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *const std___cpp2rust_hash_node_int_ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *const std___cpp2rust_hash_node_int_ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let mut count : usize = __cpp2rust_next_bucket_count_2 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_int_ , mut code : usize , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); { let mut after : bool = ( ! ( true ) ) && ( ( ( ( * this ) . size_ ) <= ( 20_usize ) ) ) ;
;
;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
let mut previous : *mut std___cpp2rust_hash_link = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __before ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , code , ) ;
;
;
if ( previous ).is_null() { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , bucket , ) ;
} else { if after { previous = ( * previous ) . next ;
} ( * node ) . __base . next = ( * previous ) . next ;
( * previous ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
if ( ! ( ( ( * node ) . __base . next ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * node ) . __base . next ) .cast_const() , ) ) != ( bucket ) ) ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * node ) . __base . next ) .cast_const() , ) ) as isize ) ) = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} } } ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __before ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> *mut std___cpp2rust_hash_link { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let key = (key.as_ptr() as *const i32 ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
let mut previous : *mut std___cpp2rust_hash_link = ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ;
;
;
if ( previous ).is_null() { return std::ptr::null_mut() ;
} 'loop_: while ( ! ( ( ( * previous ) . next ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(this ) , ( ( * previous ) . next ) .cast_const() , ) ) == ( bucket ) ) ) { if ( ( ( ( * (derived_ptr!(( * previous ) . next , std___cpp2rust_hash_node_int_, __base) as *mut std___cpp2rust_hash_node_int_ ) ) . code ) == ( code ) ) ) && ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_::__key ( ( ( * previous ) . next ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { return previous ;
} previous = ( * previous ) . next ;
} return std::ptr::null_mut() ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_int_ , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
{ return std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __attach ( LvalueRef::bind(this ) , node , code , ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
if ( ! ( false ) ) && ( ! ( ( previous ).is_null() ) ) && ( ( ( previous_bucket ) == ( bucket ) ) ) { ( * link ) . next = ( * previous ) . next ;
( * previous ) . next = link ;
if ( ! ( ( ( * link ) . next ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) != ( bucket ) ) ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} } else { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *mut std___cpp2rust_hash_node_int_ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_int_ = { let __p: *mut std___cpp2rust_hash_node_int_  = Box::leak(Box::new(<std___cpp2rust_hash_node_int_ >::zero_init())); std___cpp2rust_hash_node_int_::constructor_1_3(__p, LvalueRef::bind(& mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *mut std___cpp2rust_hash_node_int_ ) ) . value )) ;
__p } ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *mut std___cpp2rust_hash_node_int_ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __find_72_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_int_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let key = (key.as_ptr() as *const i32 ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_int_ = (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *mut std___cpp2rust_hash_node_int_ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} unsafe fn __after_equal_73_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut link : *mut std___cpp2rust_hash_link , ) -> *mut std___cpp2rust_hash_link { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let key = (key.as_ptr() as *const i32 ); 'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { link = ( * link ) . next ;
} return link ;
} }
impl Destructible for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: clear ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: PH,
    equal_: std_equal_to_P_,
}
impl std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<PH >>, equal: LvalueRef<Const<std_equal_to_P_ >>, ) { let hash = (hash.as_ptr() as *const PH ); let equal = (equal.as_ptr() as *const std_equal_to_P_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _count: usize  = std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn constructor_4(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<P >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *const std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) . value ) , ) ).as_ptr() as *const P ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *const std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); let mut count : usize = __cpp2rust_next_bucket_count_2 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); let mut code : usize = PH :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const P ) ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ = std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __find_72_struct_P ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const P ) ) , code , ) ;
;
;
if ! ( found ).is_null() { { let __p = node ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
__return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(&raw mut __v, (base_ptr!(found , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __attach ( LvalueRef::bind(this ) , node , code , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ = { let __p: *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >::zero_init())); std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_2(__p, LvalueRef::bind(& mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) . value )) ;
__p } ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} pub unsafe fn emplace_31_struct_P_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool) , args_0: RvalueRef<P >, args_1 : *const [ libc::c_char ; 2] , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); let args_0 = (args_0.as_ptr() as *mut P ); std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __insert_node ( LvalueRef::bind(this ) , __return , { let __p: *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >::zero_init())); std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_1(__p, RvalueRef::bind(args_0 ), args_1 ) ;
__p } , ) ;
return ;
;
} unsafe fn __find_72_struct_P ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<P >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); let key = (key.as_ptr() as *const P ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_P_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const P ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: clear ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: StringHash,
    equal_: std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<StringHash >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let hash = (hash.as_ptr() as *const StringHash ); let equal = (equal.as_ptr() as *const std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn constructor_4(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} pub unsafe fn insert_25 ( this: LvalueRef<Self> , value: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); let value = (value.as_ptr() as *mut (Vec<libc::c_char>, i32) ); { return std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __insert_node ( LvalueRef::bind(this ) , { let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init())); std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_1(__p, RvalueRef::bind(value )) ;
__p } , ) ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn equal_range_45 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_) , key: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut first : *mut std___cpp2rust_hash_link = (base_ptr!(( { let _key: *const Vec<libc::c_char>  = key ; let _code: usize  = StringHash::hash((&( * key ) )) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __find_72_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ;
;
;
__return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, first ) ;
__v } ), ({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __after_equal_73_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , first , ) ) ;
__v } )) ) ;
return ;
;
} unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); let mut count : usize = __cpp2rust_next_bucket_count_2 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); { let mut after : bool = ( ! ( false ) ) && ( ( ( ( * this ) . size_ ) <= ( 20_usize ) ) ) ;
;
;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
let mut previous : *mut std___cpp2rust_hash_link = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __before ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , code , ) ;
;
;
if ( previous ).is_null() { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , bucket , ) ;
} else { if after { previous = ( * previous ) . next ;
} ( * node ) . __base . next = ( * previous ) . next ;
( * previous ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
if ( ! ( ( ( * node ) . __base . next ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * node ) . __base . next ) .cast_const() , ) ) != ( bucket ) ) ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * node ) . __base . next ) .cast_const() , ) ) as isize ) ) = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} } } ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __before ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, mut code : usize , ) -> *mut std___cpp2rust_hash_link { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
let mut previous : *mut std___cpp2rust_hash_link = ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ;
;
;
if ( previous ).is_null() { return std::ptr::null_mut() ;
} 'loop_: while ( ! ( ( ( * previous ) . next ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(this ) , ( ( * previous ) . next ) .cast_const() , ) ) == ( bucket ) ) ) { if ( ( ( ( * (derived_ptr!(( * previous ) . next , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . code ) == ( code ) ) ) && ( std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::__key ( ( ( * previous ) . next ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { return previous ;
} previous = ( * previous ) . next ;
} return std::ptr::null_mut() ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); let mut code : usize = StringHash::hash((&( * ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) )) ;
;
;
{ return std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __attach ( LvalueRef::bind(this ) , node , code , ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
if ( ! ( false ) ) && ( ! ( ( previous ).is_null() ) ) && ( ( ( previous_bucket ) == ( bucket ) ) ) { ( * link ) . next = ( * previous ) . next ;
( * previous ) . next = link ;
if ( ! ( ( ( * link ) . next ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) != ( bucket ) ) ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} } else { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = { let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init())); std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_3(__p, LvalueRef::bind(& mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value )) ;
__p } ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} pub unsafe fn emplace_31_const_char__ref_arr2arr_int ( this: LvalueRef<Self> , args_0 : *const [ libc::c_char ; 2] , args_1: RvalueRef<i32 >, ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); let args_1 = (args_1.as_ptr() as *mut i32 ); return std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __insert_node ( LvalueRef::bind(this ) , { let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init())); std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_2(__p, args_0 , RvalueRef::bind(args_1 )) ;
__p } , ) ;
} unsafe fn __find_72_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} unsafe fn __after_equal_73_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, mut link : *mut std___cpp2rust_hash_link , ) -> *mut std___cpp2rust_hash_link { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); 'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { link = ( * link ) . next ;
} return link ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: clear ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: StringHash,
    equal_: std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<StringHash >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let hash = (hash.as_ptr() as *const StringHash ); let equal = (equal.as_ptr() as *const std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn constructor_4(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_10 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} pub unsafe fn insert_25 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_, bool) , value: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let value = (value.as_ptr() as *mut Vec<libc::c_char> ); { let mut code : usize = StringHash::hash((&( * ((std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) )) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __find_72_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __attach ( LvalueRef::bind(this ) , { let __p: *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init())); std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p, RvalueRef::bind(value )) ;
__p } , code , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *const std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *const std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let mut count : usize = __cpp2rust_next_bucket_count_2 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ = { let __p: *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init())); std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_2(__p, LvalueRef::bind(& mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value )) ;
__p } ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __find_72_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ = (derived_ptr!(link , std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: clear ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_double_,
    equal_: std_equal_to_double_,
}
impl std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ { pub unsafe fn constructor_3(this: *mut Self, values: ParameterObject<CxxInitializerList<f64> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_double_ >>, equal: LvalueRef<Const<std_equal_to_double_ >>, ) { let values = (values.as_ptr() as *mut CxxInitializerList<f64> ); let hash = (hash.as_ptr() as *const std_hash_double_ ); let equal = (equal.as_ptr() as *const std_equal_to_double_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __reset ( LvalueRef::bind(this ) , 1_usize , ) ;
{ } ( { let _count: usize  = std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __reset ( LvalueRef::bind(this ) , _count , ) } ) ;
{ ;
let mut __begin0 : *const f64 = (( * values ) ).begin() ;
;
;
let mut __end0 : *const f64 = (( * values ) ).end() ;
;
;
'loop_: for _ in Iterator::new( (& mut __begin0 ).bind_lvalue() , (& mut __end0 ).bind_lvalue_const() ) { let value : *const f64 = & ( * __begin0 ) ;
;
;
{ let mut __v: (std___cpp2rust_hash_iterator_double__true_, bool)  = ZeroInitialization::zero_init(); std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: insert_24 ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( value ) , ) ;
} ;
} } } pub unsafe fn constructor_4(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_10 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_double__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); return { let mut __v: std___cpp2rust_hash_iterator_double__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_double__true_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_double__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); return { let mut __v: std___cpp2rust_hash_iterator_double__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_double__true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} pub unsafe fn insert_24 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_double__true_, bool) , value: LvalueRef<Const<f64 >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); let value = (value.as_ptr() as *const f64 ); { let mut code : usize = std_hash_double_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * ((std___cpp2rust_key_of_set_double_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const f64 ) ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_double_ = std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __find_72_double ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_double_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const f64 ) ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_double__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_double__true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __attach ( LvalueRef::bind(this ) , { let __p: *mut std___cpp2rust_hash_node_double_  = Box::leak(Box::new(<std___cpp2rust_hash_node_double_ >::zero_init())); std___cpp2rust_hash_node_double_::constructor_1_1(__p, LvalueRef::bind(value )) ;
__p } , code , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<f64 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_set_double_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_double_, __base) as *const std___cpp2rust_hash_node_double_ ) ) . value ) , ) ).as_ptr() as *const f64 ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_double_, __base) as *const std___cpp2rust_hash_node_double_ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); let mut count : usize = __cpp2rust_next_bucket_count_2 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_double_ , mut code : usize , ) -> std___cpp2rust_hash_iterator_double__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_double__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_double__true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_hash_node_double_, __base) as *mut std___cpp2rust_hash_node_double_ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_double_ = { let __p: *mut std___cpp2rust_hash_node_double_  = Box::leak(Box::new(<std___cpp2rust_hash_node_double_ >::zero_init())); std___cpp2rust_hash_node_double_::constructor_1_2(__p, LvalueRef::bind(& mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_double_, __base) as *mut std___cpp2rust_hash_node_double_ ) ) . value )) ;
__p } ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_double_, __base) as *mut std___cpp2rust_hash_node_double_ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __find_72_double ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<f64 >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_double_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); let key = (key.as_ptr() as *const f64 ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_double_ = (derived_ptr!(link , std___cpp2rust_hash_node_double_, __base) as *mut std___cpp2rust_hash_node_double_ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_double_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const f64 ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: clear ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
pub unsafe fn __cpp2rust_unordered_unique_equal_11(
    a: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>,
    b: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ );
    let b = (b.as_ptr() as *const std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ );
    if ( ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: size ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ) != ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: size ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ) ) { return false ;
}
    {
        let mut i : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: begin_11 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ;
        'loop_: while {
            temporary!(__tmp_4: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());
            !({
                let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ = &i;
                temporary!(__tmp_4 = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: end_14 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
                operator_eq_10(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_4))
            })
        } {
            'for_body: {
                let mut j : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: find_42 ( LvalueRef::bind(&raw const ( * b ) . __base ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_::__key_of ( i , ) ).as_ptr() as *const i32 ) ) , ) ;
                if {
                    temporary!(__tmp_5: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());
                    ( ( { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = & j ; temporary!(__tmp_5 = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: end_14 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ); operator_eq_10 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_5 ) , ) } ) ) || ( ! ( ( Cpp17EqualityComparable::is_equal((((std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ :: operator_deref ( LvalueRef::bind(&raw const i ) , ) ).as_ptr() as *const (i32, i32) ) ).bind_lvalue_const(), (((std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ :: operator_deref ( LvalueRef::bind(&raw const j ) , ) ).as_ptr() as *const (i32, i32) ) ).bind_lvalue_const()) ) ) )
                } {
                    return false;
                }
            }
            std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::operator_inc_6(
                LvalueRef::bind(&raw mut i),
            );
        }
    }
    return true;
}
static mut small_3: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_4: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
    [
        17_u32,
        19_u32,
        23_u32,
        29_u32,
        31_u32,
        37_u32,
        41_u32,
        43_u32,
        47_u32,
        53_u32,
        59_u32,
        61_u32,
        67_u32,
        71_u32,
        73_u32,
        79_u32,
        83_u32,
        89_u32,
        97_u32,
        103_u32,
        109_u32,
        113_u32,
        127_u32,
        137_u32,
        139_u32,
        149_u32,
        157_u32,
        167_u32,
        179_u32,
        193_u32,
        199_u32,
        211_u32,
        227_u32,
        241_u32,
        257_u32,
        277_u32,
        293_u32,
        313_u32,
        337_u32,
        359_u32,
        383_u32,
        409_u32,
        439_u32,
        467_u32,
        503_u32,
        541_u32,
        577_u32,
        619_u32,
        661_u32,
        709_u32,
        761_u32,
        823_u32,
        887_u32,
        953_u32,
        1031_u32,
        1109_u32,
        1193_u32,
        1289_u32,
        1381_u32,
        1493_u32,
        1613_u32,
        1741_u32,
        1879_u32,
        2029_u32,
        2179_u32,
        2357_u32,
        2549_u32,
        2753_u32,
        2971_u32,
        3209_u32,
        3469_u32,
        3739_u32,
        4027_u32,
        4349_u32,
        4703_u32,
        5087_u32,
        5503_u32,
        5953_u32,
        6427_u32,
        6949_u32,
        7517_u32,
        8123_u32,
        8783_u32,
        9497_u32,
        10273_u32,
        11113_u32,
        12011_u32,
        12983_u32,
        14033_u32,
        15173_u32,
        16411_u32,
        17749_u32,
        19183_u32,
        20753_u32,
        22447_u32,
        24281_u32,
        26267_u32,
        28411_u32,
        30727_u32,
        33223_u32,
        35933_u32,
        38873_u32,
        42043_u32,
        45481_u32,
        49201_u32,
        53201_u32,
        57557_u32,
        62233_u32,
        67307_u32,
        72817_u32,
        78779_u32,
        85229_u32,
        92203_u32,
        99733_u32,
        107897_u32,
        116731_u32,
        126271_u32,
        136607_u32,
        147793_u32,
        159871_u32,
        172933_u32,
        187091_u32,
        202409_u32,
        218971_u32,
        236897_u32,
        256279_u32,
        277261_u32,
        299951_u32,
        324503_u32,
        351061_u32,
        379787_u32,
        410857_u32,
        444487_u32,
        480881_u32,
        520241_u32,
        562841_u32,
        608903_u32,
        658753_u32,
        712697_u32,
        771049_u32,
        834181_u32,
        902483_u32,
        976369_u32,
        1056323_u32,
        1142821_u32,
        1236397_u32,
        1337629_u32,
        1447153_u32,
        1565659_u32,
        1693859_u32,
        1832561_u32,
        1982627_u32,
        2144977_u32,
        2320627_u32,
        2510653_u32,
        2716249_u32,
        2938679_u32,
        3179303_u32,
        3439651_u32,
        3721303_u32,
        4026031_u32,
        4355707_u32,
        4712381_u32,
        5098259_u32,
        5515729_u32,
        5967347_u32,
        6456007_u32,
        6984629_u32,
        7556579_u32,
        8175383_u32,
        8844859_u32,
        9569143_u32,
        10352717_u32,
        11200489_u32,
        12117689_u32,
        13109983_u32,
        14183539_u32,
        15345007_u32,
        16601593_u32,
        17961079_u32,
        19431899_u32,
        21023161_u32,
        22744717_u32,
        24607243_u32,
        26622317_u32,
        28802401_u32,
        31160981_u32,
        33712729_u32,
        36473443_u32,
        39460231_u32,
        42691603_u32,
        46187573_u32,
        49969847_u32,
        54061849_u32,
        58488943_u32,
        63278561_u32,
        68460391_u32,
        74066549_u32,
        80131819_u32,
        86693767_u32,
        93793069_u32,
        101473717_u32,
        109783337_u32,
        118773397_u32,
        128499677_u32,
        139022417_u32,
        150406843_u32,
        162723577_u32,
        176048909_u32,
        190465427_u32,
        206062531_u32,
        222936881_u32,
        241193053_u32,
        260944219_u32,
        282312799_u32,
        305431229_u32,
        330442829_u32,
        357502601_u32,
        386778277_u32,
        418451333_u32,
        452718089_u32,
        489790921_u32,
        529899637_u32,
        573292817_u32,
        620239453_u32,
        671030513_u32,
        725980837_u32,
        785430967_u32,
        849749479_u32,
        919334987_u32,
        994618837_u32,
        1076067617_u32,
        1164186217_u32,
        1259520799_u32,
        1362662261_u32,
        1474249943_u32,
        1594975441_u32,
        1725587117_u32,
        1866894511_u32,
    ]
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ , }
impl Upcast<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_> for std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { unsafe fn upcast(__p: *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ ) -> *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ) } }
impl Downcast<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ ) -> *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  { (derived_ptr!(__p, std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___, __base) as *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ ) } }
impl std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_6: std_hash_int_ = ZeroInitialization::zero_init());temporary!(__tmp_7: std_equal_to_int_ = ZeroInitialization::zero_init());std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_6 = <std_hash_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_7 = <std_equal_to_int_ >::default() ) )) } ;
} pub unsafe fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ ); let key = (key.as_ptr() as *mut i32 ); let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , ( * key ) , ) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { node = { let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_int__int__ >::zero_init())); std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_2_3(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key )) ;
__p } ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn at_4 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ ); let key = (key.as_ptr() as *const i32 ); let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = ( { let _key: *const i32  = key ; let _code: usize  = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( _key ) , _code , ) } ) ;
;
;
if ( node ).is_null() { std::process::abort() ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ ); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_::constructor_4(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ ); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_::constructor_5(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_8_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, bool) , key: RvalueRef<i32 >, args: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ ); let key = (key.as_ptr() as *mut i32 ); let args = (args.as_ptr() as *mut i32 ); let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , ( * key ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , { let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_int__int__ >::zero_init())); std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_2_4(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key ), RvalueRef::bind(args )) ;
__p } , code , ) ), (true )) ) ;
return ;
;
} pub unsafe fn insert_or_assign_9_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, bool) , key: RvalueRef<i32 >, value: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ ); let key = (key.as_ptr() as *mut i32 ); let value = (value.as_ptr() as *mut i32 ); let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , ( * key ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ! ( node ).is_null() { (( * node ) . value ).1 = ( * value ) ;
__return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , { let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_int__int__ >::zero_init())); std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_2(__p, RvalueRef::bind(key ), RvalueRef::bind(value )) ;
__p } , code , ) ), (true )) ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_> for std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { unsafe fn upcast(__p: *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ) -> *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ) } }
impl Downcast<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___> for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ) -> *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  { (derived_ptr!(__p, std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___, __base) as *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ) } }
impl std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_8: StringHash = ZeroInitialization::zero_init());temporary!(__tmp_9: std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_8 = StringHash ) ), LvalueRef::bind(temporary!(__tmp_9 = <std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ) )) } ;
} pub unsafe fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let mut code : usize = StringHash::hash((&( * key ) )) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __find_72_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { node = { let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init())); std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_2_4(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key )) ;
__p } ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn at_4 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = ( { let _key: *const Vec<libc::c_char>  = key ; let _code: usize  = StringHash::hash((&( * key ) )) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __find_72_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( _key ) , _code , ) } ) ;
;
;
if ( node ).is_null() { std::process::abort() ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_4(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_5(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub __base : std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ , }
impl Upcast<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_> for std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { unsafe fn upcast(__p: *mut std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ) -> *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ) } }
impl Downcast<std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____> for std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ ) -> *mut std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____  { (derived_ptr!(__p, std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____, __base) as *mut std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ) } }
impl std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_10: PH = ZeroInitialization::zero_init());temporary!(__tmp_11: std_equal_to_P_ = ZeroInitialization::zero_init());std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_10 = <PH >::default() ) ), LvalueRef::bind(temporary!(__tmp_11 = <std_equal_to_P_ >::default() ) )) } ;
} pub unsafe fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<P >, ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); let key = (key.as_ptr() as *mut P ); let mut code : usize = PH :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , LvalueRef ::bind ( key ) , ) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ = std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __find_72_struct_P ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { node = { let __p: *mut std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >::zero_init())); std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2_3(__p, <std___cpp2rust_mapped >::default() , RvalueRef::bind(key )) ;
__p } ;
std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_::constructor_4(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_::constructor_5(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
pub unsafe fn operator_eq_12(
    a: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>,
    b: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ );
    let b = (b.as_ptr() as *const std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ );
    return __cpp2rust_unordered_unique_equal_11(LvalueRef::bind(a), LvalueRef::bind(b));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_> for std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { unsafe fn upcast(__p: *mut std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ) -> *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ) } }
impl Downcast<std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___> for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ ) -> *mut std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  { (derived_ptr!(__p, std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___, __base) as *mut std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ) } }
impl std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_12: StringHash = ZeroInitialization::zero_init());temporary!(__tmp_13: std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_12 = StringHash ) ), LvalueRef::bind(temporary!(__tmp_13 = <std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ) )) } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_4(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_5(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ { pub __base : std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ , }
impl Upcast<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_> for std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ { unsafe fn upcast(__p: *mut std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ ) -> *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ) } }
impl Downcast<std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__> for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ ) -> *mut std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__  { (derived_ptr!(__p, std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__, __base) as *mut std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ ) } }
impl std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__>,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__);
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_::constructor_4(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__);
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_::constructor_5(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        __a0: ParameterObject<CxxInitializerList<i32>>,
        mut __a1: usize,
        __a2: LvalueRef<Const<std_hash_int_>>,
        __a3: LvalueRef<Const<std_equal_to_int_>>,
    ) {
        let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<i32>);
        let __a2 = (__a2.as_ptr() as *const std_hash_int_);
        let __a3 = (__a3.as_ptr() as *const std_equal_to_int_);
        {
            temporary!(__tmp_14: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_::constructor_3(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_14 = ( * __a0 ) .clone() )) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ))
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_> for std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn upcast(__p: *mut std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) -> *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ) } }
impl Downcast<std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ ) -> *mut std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  { (derived_ptr!(__p, std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) } }
impl std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_15: StringHash = ZeroInitialization::zero_init());temporary!(__tmp_16: std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_15 = StringHash ) ), LvalueRef::bind(temporary!(__tmp_16 = <std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ) )) } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_4(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_5(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ { pub __base : std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ , }
impl Upcast<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_> for std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ { unsafe fn upcast(__p: *mut std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ ) -> *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ) } }
impl Downcast<std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__> for std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ ) -> *mut std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__  { (derived_ptr!(__p, std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__, __base) as *mut std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ ) } }
impl std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ );
        std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_::constructor_4(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ );
        std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_::constructor_5(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        __a0: ParameterObject<CxxInitializerList<f64>>,
        mut __a1: usize,
        __a2: LvalueRef<Const<std_hash_double_>>,
        __a3: LvalueRef<Const<std_equal_to_double_>>,
    ) {
        let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<f64>);
        let __a2 = (__a2.as_ptr() as *const std_hash_double_);
        let __a3 = (__a3.as_ptr() as *const std_equal_to_double_);
        {
            temporary!(__tmp_17: CxxInitializerList<f64> = ZeroInitialization::zero_init());
            std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_::constructor_3(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_17 = ( * __a0 ) .clone() )) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ))
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ { pub __base : std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ , }
impl Upcast<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_> for std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ { unsafe fn upcast(__p: *mut std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ ) -> *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ) } }
impl Downcast<std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__> for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ ) -> *mut std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__  { (derived_ptr!(__p, std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__, __base) as *mut std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ ) } }
impl std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__,
            >,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ );
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_::constructor_4(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ );
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_::constructor_5(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        __a0: ParameterObject<CxxInitializerList<i32>>,
        mut __a1: usize,
        __a2: LvalueRef<Const<std_hash_int_>>,
        __a3: LvalueRef<Const<std_equal_to_int_>>,
    ) {
        let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<i32>);
        let __a2 = (__a2.as_ptr() as *const std_hash_int_);
        let __a3 = (__a3.as_ptr() as *const std_equal_to_int_);
        {
            temporary!(__tmp_18: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_::constructor_3(&raw mut (*this).__base, ParameterObject::bind(temporary!(__tmp_18 = ( * __a0 ) .clone() )) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ))
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub x: i32,
    pub y: i32,
}
impl P {
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = (this.as_ptr() as *const P);
        let o = (o.as_ptr() as *const P);
        return (((*this).x) == ((*o).x)) && (((*this).y) == ((*o).y));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct PH {
    __empty: u8,
}
impl PH {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, p: LvalueRef<Const<P>>) -> usize {
        let this = (this.as_ptr() as *const PH);
        let p = (p.as_ptr() as *const P);
        return (((((*p).x) * (31)) + ((*p).y)) as usize);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(u, std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1());
    {
        temporary!(__tmp_19: i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_19 = 4 ); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut u ) , RvalueRef ::bind ( & mut __tmp_19 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 5
    };
    {
        temporary!(__tmp_20: i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_20 = 1 ); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut u ) , RvalueRef ::bind ( & mut __tmp_20 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 2
    };
    {
        temporary!(__tmp_21: i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_21 = 4 ); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut u ) , RvalueRef ::bind ( & mut __tmp_21 ) , ) } ) ).as_ptr() as *mut i32 ) ) .prefix_inc()
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (60)) {
            'for_body: {
                {
                    temporary!(__tmp_22: i32 = ZeroInitialization::zero_init());
                    ( * ((( { temporary!(__tmp_22 = ( ( i ) * ( 7 ) ) ); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut u ) , RvalueRef ::bind ( & mut __tmp_22 ) , ) } ) ).as_ptr() as *mut i32 ) ) += i
                };
            }
            i.postfix_inc();
        }
    }
    {
        let mut __begin1 : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: begin_10 ( LvalueRef::bind(&raw mut u . __base ) , ) ;
        let mut __end1 : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: end_13 ( LvalueRef::bind(&raw mut u . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ =
                &__begin1;
            operator_eq_5(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let __decomp_13 : *mut (i32, i32) = & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (i32, i32) ) ) ;
                let k: *const i32 = &mut *(*__decomp_13).get_mut::<0>();
                let v: *mut i32 = &mut *(*__decomp_13).get_mut::<1>();
                libc::printf(c"%d:%d ".as_ptr() as *const libc::c_char, (*k), (*v));
            }
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    libc:: printf ( c"%zu %zu\n" .as_ptr() as *const libc::c_char , ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: size ( LvalueRef::bind(&raw const u . __base ) , ) ) , ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: bucket_count ( LvalueRef::bind(&raw const u . __base ) , ) ) , ) ;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (60)) {
            'for_body: {
                {
                    temporary!(__tmp_23: i32 = ZeroInitialization::zero_init());
                    ({
                        temporary!(__tmp_23 = ((i) * (7)));
                        std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: erase_35 ( LvalueRef::bind(&raw mut u . __base ) , LvalueRef ::bind ( & mut __tmp_23 ) , )
                    })
                };
            }
            i += 2;
        }
    }
    {
        let mut __begin1 : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: begin_10 ( LvalueRef::bind(&raw mut u . __base ) , ) ;
        let mut __end1 : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: end_13 ( LvalueRef::bind(&raw mut u . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ =
                &__begin1;
            operator_eq_5(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let p : *mut (i32, i32) = & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (i32, i32) ) ) ;
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, ((*p).0));
            }
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    {
        temporary!(__tmp_24: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%zu\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(__tmp_24 = 7);
                std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: count ( LvalueRef::bind(&raw const u . __base ) , LvalueRef ::bind ( & mut __tmp_24 ) , )
            }),
        )
    };
    let mut it: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = {
        temporary!(__tmp_25: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_25 = 21);
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: find_41 ( LvalueRef::bind(&raw mut u . __base ) , LvalueRef ::bind ( & mut __tmp_25 ) , )
        })
    };
    if {
        temporary!(__tmp_26: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        !({
            let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = &it;
            temporary!(__tmp_26 = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: end_13 ( LvalueRef::bind(&raw mut u . __base ) , ) );
            operator_eq_5(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_26))
        })
    } {
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ((*std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind(&raw const it),
            ))
            .1),
        );
    }
    object!(w, std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_1());
    let mut t: [*const libc::c_char; 7] = [
        c"the".as_ptr(),
        c"cat".as_ptr(),
        c"the".as_ptr(),
        c"dog".as_ptr(),
        c"a".as_ptr(),
        c"cat".as_ptr(),
        c"the".as_ptr(),
    ];
    {
        let mut __begin1: *mut *const libc::c_char = t.as_mut_ptr();
        let mut __end1: *mut *const libc::c_char = t.as_mut_ptr().offset((7_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut s: *const libc::c_char = (*__begin1);
            {
                temporary!(__tmp_27: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ( * ((( { temporary!(__tmp_27 = std::slice::from_raw_parts((s ), (0..).take_while(|&i| *(s ).add(i) != 0).count() + 1).to_vec() ); std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ :: operator_index_3 ( LvalueRef::bind(&raw mut w ) , RvalueRef ::bind ( & mut __tmp_27 ) , ) } ) ).as_ptr() as *mut i32 ) ) .postfix_inc()
            };
        }
    }
    {
        let mut __begin1 : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: begin_10 ( LvalueRef::bind(&raw mut w . __base ) , ) ;
        let mut __end1 : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: end_13 ( LvalueRef::bind(&raw mut w . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = & __begin1 ;
            operator_eq_6(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let p : *const (Vec<libc::c_char>, i32) = & ( * ((std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ;
                libc::printf(
                    c"%s=%d ".as_ptr() as *const libc::c_char,
                    (((*p).0).as_ptr()),
                    ((*p).1),
                );
            }
            std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        temporary!(__tmp_28: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char , ( ( * ((( { temporary!(__tmp_28 = std::slice::from_raw_parts((c"the" .as_ptr() ), (0..).take_while(|&i| *(c"the" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ :: at_4 ( LvalueRef::bind(&raw mut w ) , LvalueRef ::bind ( & mut __tmp_28 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) , )
    };
    object!(
        s,
        (std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__),
        |s| {
            temporary!(__tmp_30: [ i32 ; 5] = ZeroInitialization::zero_init());
            temporary!(__tmp_29: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_31: std_hash_int_ = ZeroInitialization::zero_init());
            temporary!(__tmp_32: std_equal_to_int_ = ZeroInitialization::zero_init());
            std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__::constructor_7(s, ParameterObject::bind(temporary!(__tmp_29 = CxxInitializerList::new(((temporary!(__tmp_30 = [ 5 , 1 , 5 , 9 , 30 , ] )  as *const i32 )), 5) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_31 = <std_hash_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_32 = <std_equal_to_int_ >::default() ) ))
        }
    );
    {
        temporary!(__tmp_33: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_hash_iterator_int__true_, bool) =
                ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_33 = 12);
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: insert_25 ( LvalueRef::bind(&raw mut s . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_33 ) , )
            });
        }
    };
    {
        let mut __begin1 : std___cpp2rust_hash_iterator_int__true_ = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: begin_10 ( LvalueRef::bind(&raw mut s . __base ) , ) ;
        let mut __end1 : std___cpp2rust_hash_iterator_int__true_ = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: end_13 ( LvalueRef::bind(&raw mut s . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_hash_iterator_int__true_ = &__begin1;
            operator_eq_7(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut x: i32 = (*((std___cpp2rust_hash_iterator_int__true_::operator_deref(
                    LvalueRef::bind(&raw const __begin1),
                ))
                .as_ptr() as *const i32));
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
            }
            std___cpp2rust_hash_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    {
        temporary!(__tmp_34: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_35: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d%d\n".as_ptr() as *const libc::c_char,
            (({
                temporary!(__tmp_34 = 9);
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: contains ( LvalueRef::bind(&raw const s . __base ) , LvalueRef ::bind ( & mut __tmp_34 ) , )
            }) as i32),
            (({
                temporary!(__tmp_35 = 2);
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: contains ( LvalueRef::bind(&raw const s . __base ) , LvalueRef ::bind ( & mut __tmp_35 ) , )
            }) as i32),
        )
    };
    object!(
        ms,
        (std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__),
        |ms| {
            temporary!(__tmp_37: [ i32 ; 5] = ZeroInitialization::zero_init());
            temporary!(__tmp_36: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_38: std_hash_int_ = ZeroInitialization::zero_init());
            temporary!(__tmp_39: std_equal_to_int_ = ZeroInitialization::zero_init());
            std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__::constructor_7(ms, ParameterObject::bind(temporary!(__tmp_36 = CxxInitializerList::new(((temporary!(__tmp_37 = [ 3 , 1 , 3 , 2 , 3 , ] )  as *const i32 )), 5) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_38 = <std_hash_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_39 = <std_equal_to_int_ >::default() ) ))
        }
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (20)) {
            'for_body: {
                {
                    temporary!(__tmp_40: i32 = ZeroInitialization::zero_init());
                    ({
                        temporary!(__tmp_40 = ((i) % (6)));
                        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: insert_25 ( LvalueRef::bind(&raw mut ms . __base ) , RvalueRef ::bind ( & mut __tmp_40 ) , )
                    })
                };
            }
            i.postfix_inc();
        }
    }
    {
        let mut __begin1 : std___cpp2rust_hash_iterator_int__true_ = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: begin_10 ( LvalueRef::bind(&raw mut ms . __base ) , ) ;
        let mut __end1 : std___cpp2rust_hash_iterator_int__true_ = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: end_13 ( LvalueRef::bind(&raw mut ms . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_hash_iterator_int__true_ = &__begin1;
            operator_eq_7(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut x: i32 = (*((std___cpp2rust_hash_iterator_int__true_::operator_deref(
                    LvalueRef::bind(&raw const __begin1),
                ))
                .as_ptr() as *const i32));
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
            }
            std___cpp2rust_hash_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    {
        temporary!(__tmp_41: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%zu\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(__tmp_41 = 3);
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: erase_35 ( LvalueRef::bind(&raw mut ms . __base ) , LvalueRef ::bind ( & mut __tmp_41 ) , )
            }),
        )
    };
    {
        let mut __begin1 : std___cpp2rust_hash_iterator_int__true_ = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: begin_10 ( LvalueRef::bind(&raw mut ms . __base ) , ) ;
        let mut __end1 : std___cpp2rust_hash_iterator_int__true_ = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: end_13 ( LvalueRef::bind(&raw mut ms . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_hash_iterator_int__true_ = &__begin1;
            operator_eq_7(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut x: i32 = (*((std___cpp2rust_hash_iterator_int__true_::operator_deref(
                    LvalueRef::bind(&raw const __begin1),
                ))
                .as_ptr() as *const i32));
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
            }
            std___cpp2rust_hash_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(pm, std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1());
    {
        temporary!(__tmp_43: P = ZeroInitialization::zero_init());
        match ((((( { temporary!(__tmp_43 = P { x : 1 , y : 2 , } ); std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_index_3 ( LvalueRef::bind(&raw mut pm ) , RvalueRef ::bind ( & mut __tmp_43 ) , ) } ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char> ),) { (__tmp_42,) => { {let mut __s = ::std::slice::from_raw_parts((c"a" .as_ptr() ), libc::strlen((c"a" .as_ptr() ))).to_vec(); __s.push(0); (( * __tmp_42 ) ) = __s;} } }
    };
    {
        temporary!(__tmp_44: P = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_, bool)  = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_44 = P { x: 3, y: 4 });
                std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: emplace_31_struct_P_const_char__ref_arr2arr ( LvalueRef::bind(&raw mut pm . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_44 ) , & std::mem::transmute(*b"b\0") , )
            });
        }
    };
    {
        temporary!(__tmp_45: P = ZeroInitialization::zero_init());
        libc:: printf ( c"%s %zu\n" .as_ptr() as *const libc::c_char , ( (( * ((( { temporary!(__tmp_45 = P { x : 3 , y : 4 , } ); std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_index_3 ( LvalueRef::bind(&raw mut pm ) , RvalueRef ::bind ( & mut __tmp_45 ) , ) } ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ).as_ptr() ) , ( std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: size ( LvalueRef::bind(&raw const pm . __base ) , ) ) , )
    };
    object!(mm, std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_1());
    {
        temporary!(__tmp_46: (Vec<libc::c_char>, i32) = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_46 = (
                    (std::slice::from_raw_parts(
                        (c"k".as_ptr()),
                        (0..).take_while(|&i| *(c"k".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()),
                    (1)
                )
            );
            std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: insert_25 ( LvalueRef::bind(&raw mut mm . __base ) , RvalueRef ::bind ( & mut __tmp_46 ) , )
        })
    };
    {
        temporary!(__tmp_47: (Vec<libc::c_char>, i32) = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_47 = (
                    (std::slice::from_raw_parts(
                        (c"j".as_ptr()),
                        (0..).take_while(|&i| *(c"j".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()),
                    (2)
                )
            );
            std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: insert_25 ( LvalueRef::bind(&raw mut mm . __base ) , RvalueRef ::bind ( & mut __tmp_47 ) , )
        })
    };
    {
        temporary!(__tmp_48: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_48 = 3);
            std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: emplace_31_const_char__ref_arr2arr_int ( LvalueRef::bind(&raw mut mm . __base ) , & std::mem::transmute(*b"k\0") , RvalueRef ::bind ( & mut __tmp_48 ) , )
        })
    };
    object!(r, ((std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_) ), |r| { temporary!(__tmp_49: Vec<libc::c_char> = ZeroInitialization::zero_init());( { temporary!(__tmp_49 = std::slice::from_raw_parts((c"k" .as_ptr() ), (0..).take_while(|&i| *(c"k" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: equal_range_45 ( LvalueRef::bind(&raw mut mm . __base ) , r , LvalueRef ::bind ( & mut __tmp_49 ) , ) } )  });
    {
        let mut i : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = (r ).0 ;
        'loop_: while !({
            let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = & i ;
            operator_eq_6(LvalueRef::bind(_a), LvalueRef::bind(&(r).1))
        }) {
            'for_body: {
                libc:: printf ( c"%d " .as_ptr() as *const libc::c_char , ( (( * std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(&raw const i ) , ) ) ).1 ) , ) ;
            }
            std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut i ) , ) ;
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(u2, std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_3(LvalueRef::bind(& u )));
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        (({
            let _a: *const std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  = & u2 ;
            operator_eq_12(LvalueRef::bind(_a), LvalueRef::bind(&u))
        }) as i32),
    );
    {
        temporary!(__tmp_50: i32 = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_50 = 1000 ); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut u2 ) , RvalueRef ::bind ( & mut __tmp_50 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 1
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (({
            let _a: *const std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  = & u2 ;
            operator_eq_12(LvalueRef::bind(_a), LvalueRef::bind(&u))
        }) as i32),
    );
    object!(
        res,
        ((
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_,
            bool
        )),
        |res| {
            temporary!(__tmp_51: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_52: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_51 = 1000);
                temporary!(__tmp_52 = 4);
                std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int ( LvalueRef::bind(&raw mut u2 ) , res , RvalueRef ::bind ( & mut __tmp_51 ) , RvalueRef ::bind ( & mut __tmp_52 ) , )
            })
        }
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (((res).1) as i32),
        ((*std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_arrow(
            LvalueRef::bind(&raw const (res).0),
        ))
        .1),
    );
    {
        temporary!(__tmp_53: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_54: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_hash_iterator_std_pair_const_int__int___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_53 = 1000);
                temporary!(__tmp_54 = 9);
                std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: insert_or_assign_9_int ( LvalueRef::bind(&raw mut u2 ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_53 ) , RvalueRef ::bind ( & mut __tmp_54 ) , )
            });
        }
    };
    {
        temporary!(__tmp_55: i32 = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char , ( ( * ((( { temporary!(__tmp_55 = 1000 ); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: at_4 ( LvalueRef::bind(&raw mut u2 ) , LvalueRef ::bind ( & mut __tmp_55 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) , )
    };
    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: reserve ( LvalueRef::bind(&raw mut u2 . __base ) , 500_usize , ) ;
    {
        let mut __begin1 : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: begin_10 ( LvalueRef::bind(&raw mut u2 . __base ) , ) ;
        let mut __end1 : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: end_13 ( LvalueRef::bind(&raw mut u2 . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ =
                &__begin1;
            operator_eq_5(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let p : *mut (i32, i32) = & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (i32, i32) ) ) ;
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, ((*p).0));
            }
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    assign!(u = RvalueRef(u2));
    libc:: printf ( c"%zu %zu\n" .as_ptr() as *const libc::c_char , ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: size ( LvalueRef::bind(&raw const u . __base ) , ) ) , ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: size ( LvalueRef::bind(&raw const u2 . __base ) , ) ) , ) ;
    object!(vis, std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (30)) {
            'for_body: {
                {
                    temporary!(__tmp_56: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        let mut __v: (std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_, bool)  = ZeroInitialization::zero_init();
                        ({
                            temporary!(
                                __tmp_56 = ((i) * (i))
                                    .format_into(&mut std::fmt::NumBuffer::new())
                                    .bytes()
                                    .map(|__b| __b as libc::c_char)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                            );
                            std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: insert_25 ( LvalueRef::bind(&raw mut vis . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_56 ) , )
                        });
                    }
                };
            }
            i.postfix_inc();
        }
    }
    {
        let mut __begin1 : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: begin_10 ( LvalueRef::bind(&raw mut vis . __base ) , ) ;
        let mut __end1 : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: end_13 ( LvalueRef::bind(&raw mut vis . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & __begin1 ;
            operator_eq_8(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let x : *const Vec<libc::c_char> = & ( * ((std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
                libc::printf(c"%s ".as_ptr() as *const libc::c_char, ((*x).as_ptr()));
            }
            std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(
        ds,
        (std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__),
        |ds| {
            temporary!(__tmp_58: [ f64 ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_57: CxxInitializerList<f64> = ZeroInitialization::zero_init());
            temporary!(__tmp_59: std_hash_double_ = ZeroInitialization::zero_init());
            temporary!(__tmp_60: std_equal_to_double_ = ZeroInitialization::zero_init());
            std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__::constructor_7(ds, ParameterObject::bind(temporary!(__tmp_57 = CxxInitializerList::new(((temporary!(__tmp_58 = [ 1.5_f64 , 2.5_f64 , 0_f64 , ] )  as *const f64 )), 3) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_59 = <std_hash_double_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_60 = <std_equal_to_double_ >::default() ) ))
        }
    );
    {
        let mut __begin1 : std___cpp2rust_hash_iterator_double__true_ = std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: begin_10 ( LvalueRef::bind(&raw mut ds . __base ) , ) ;
        let mut __end1 : std___cpp2rust_hash_iterator_double__true_ = std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: end_13 ( LvalueRef::bind(&raw mut ds . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_hash_iterator_double__true_ = &__begin1;
            operator_eq_9(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut d: f64 = (*((std___cpp2rust_hash_iterator_double__true_::operator_deref(
                    LvalueRef::bind(&raw const __begin1),
                ))
                .as_ptr() as *const f64));
                libc::printf(c"%g ".as_ptr() as *const libc::c_char, (d));
            }
            std___cpp2rust_hash_iterator_double__true_::operator_inc_6(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    return 0;
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(i32, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, i32) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, i32) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_int__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_hash_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type IndirectionResult = LvalueRef<(P, Vec<libc::c_char>) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(P, Vec<libc::c_char>) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (P, Vec<libc::c_char>) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type IndirectionResult = LvalueRef<Const<Vec<libc::c_char> >>; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_double__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_hash_iterator_double__true_ {
    type IndirectionResult = LvalueRef<Const<f64>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<f64>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const f64)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_double__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_double__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    type IndirectionResult = LvalueRef<Const<(i32, i32)>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, i32)>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for PH {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_P_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_double_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_double_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_hash_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_hash_iterator_double__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_double__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
