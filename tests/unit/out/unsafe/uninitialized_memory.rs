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
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct T {
    pub s: Vec<libc::c_char>,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut c: *const libc::c_char) {
        (&raw mut (*this).s).write(
            std::slice::from_raw_parts((c), (0..).take_while(|&i| *(c).add(i) != 0).count() + 1)
                .to_vec(),
        );
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut T);
        libc::printf(
            c"~%s ".as_ptr() as *const libc::c_char,
            (((*this).s).as_ptr()),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut raw_: [u8; 128] = [0_u8; 128];
    let mut t: *mut T = (raw_.as_mut_ptr() as *mut T);
    construct_at_0(t, &std::mem::transmute(*b"a\0"));
    construct_at_0(t.offset((1) as isize), &std::mem::transmute(*b"b\0"));
    destroy_at_1(t);
    destroy_at_1(t.offset((1) as isize));
    libc::puts((c"".as_ptr()));
    let mut src: [T; 3] = ZeroInitialization::zero_init();
    {
        T::constructor_1(&raw mut (*&raw mut src)[0], c"x".as_ptr());
        T::constructor_1(&raw mut (*&raw mut src)[1], c"y".as_ptr());
        T::constructor_1(&raw mut (*&raw mut src)[2], c"z".as_ptr());
    };
    let _dtor_src = DestroyGuard::new(&raw mut src);
    ({
        let _first: *mut T = src.as_mut_ptr();
        let _last: *mut T = src.as_mut_ptr().offset((3) as isize);
        uninitialized_copy_2(_first, _last, t)
    });
    ({
        let _first: *mut T = t;
        let _last: *mut T = t.offset((3) as isize);
        destroy_3(_first, _last)
    });
    libc::puts((c"".as_ptr()));
    {
        temporary!(__tmp_0: T = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_0, T::constructor_1(&raw mut __tmp_0, c"f".as_ptr()));
            uninitialized_fill_n_4(t, 2, LvalueRef::bind(&mut __tmp_0))
        })
    };
    destroy_n_5(t, 2);
    libc::puts((c"".as_ptr()));
    {
        let mut __v: (*mut T, *mut T) = ZeroInitialization::zero_init();
        uninitialized_move_n_6(&raw mut __v, src.as_mut_ptr(), 2, t);
    };
    destroy_n_5(t, 2);
    libc::puts((c"".as_ptr()));
    uninitialized_default_construct_n_7(t, 2);
    destroy_n_5(t, 2);
    libc::puts((c"".as_ptr()));
    let mut ib: [i32; 4] = [0_i32; 4];
    ({
        let _first: *mut i32 = ib.as_mut_ptr();
        let _last: *mut i32 = ib.as_mut_ptr().offset((4) as isize);
        uninitialized_value_construct_8(_first, _last)
    });
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (ib[(3) as usize]));
    uninitialized_copy_n_9(c"abc".as_ptr(), 3, ib.as_mut_ptr());
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (ib[(2) as usize]));
    let mut s: *mut Vec<libc::c_char> =
        ((c_malloc((::std::mem::size_of::<Vec<libc::c_char>>()))) as *mut Vec<libc::c_char>);
    {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_2: libc::c_char = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_1 = 3);
            temporary!(__tmp_2 = ('q' as libc::c_char));
            construct_at_10(
                s,
                RvalueRef::bind(&mut __tmp_1),
                RvalueRef::bind(&mut __tmp_2),
            )
        })
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*(s).cast_const()).as_ptr()),
    );
    destroy_at_11(s);
    c_free((s as *mut ::libc::c_void));
    return 0;
}
pub unsafe fn raw_address_12(object: LvalueRef<T>) -> *mut ::libc::c_void {
    let object = (object.as_ptr() as *mut T);
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_13(object: LvalueRef<i32>) -> *mut ::libc::c_void {
    let object = (object.as_ptr() as *mut i32);
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_14(object: LvalueRef<Vec<libc::c_char>>) -> *mut ::libc::c_void {
    let object = (object.as_ptr() as *mut Vec<libc::c_char>);
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn destroy_object_15(mut location: *mut T) {
    {
        <T as Destructible>::destroy(LvalueRef::bind(&raw mut (*location)));
    }
}
pub unsafe fn destroy_object_16(mut location: *mut i32) {
    {}
}
pub unsafe fn destroy_object_17(mut location: *mut Vec<libc::c_char>) {
    {
        Destructible::destroy(ReferenceBinding::bind_lvalue(location));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct cpp2rust_library_ConstructedRange_T_ptr_ {
    pub first: *mut T,
    pub current: *mut *mut T,
    pub done: bool,
}
impl cpp2rust_library_ConstructedRange_T_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self, current: LvalueRef<*mut T>) {
        let current = (current.as_ptr() as *mut *mut T);
        (&raw mut (*this).first).write((*current));
        (&raw mut (*this).current).write(current);
        (&raw mut (*this).done).write(false);
    }
}
impl Destructible for cpp2rust_library_ConstructedRange_T_ptr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut cpp2rust_library_ConstructedRange_T_ptr_);
        if !((*this).done) {
            'loop_: while (((*this).first) != (*(*this).current)) {
                'for_body: {
                    destroy_object_15((&mut (*(*this).first) as *mut T));
                }
                (*this).first.prefix_inc();
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct cpp2rust_library_ConstructedRange_int_ptr_ {
    pub first: *mut i32,
    pub current: *mut *mut i32,
    pub done: bool,
}
impl cpp2rust_library_ConstructedRange_int_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self, current: LvalueRef<*mut i32>) {
        let current = (current.as_ptr() as *mut *mut i32);
        (&raw mut (*this).first).write((*current));
        (&raw mut (*this).current).write(current);
        (&raw mut (*this).done).write(false);
    }
}
impl Destructible for cpp2rust_library_ConstructedRange_int_ptr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut cpp2rust_library_ConstructedRange_int_ptr_);
        if !((*this).done) {
            'loop_: while (((*this).first) != (*(*this).current)) {
                'for_body: {
                    destroy_object_16((&mut (*(*this).first) as *mut i32));
                }
                (*this).first.prefix_inc();
            }
        }
    }
}
pub unsafe fn uninitialized_copy_2(
    mut first: *mut T,
    mut last: *mut T,
    mut result: *mut T,
) -> *mut T {
    object!(
        constructed,
        cpp2rust_library_ConstructedRange_T_ptr_::constructor_1(LvalueRef::bind(&mut result))
    );
    'loop_: while ((first) != (last)) {
        'for_body: {
            {
                let __p: *mut T = (raw_address_12(LvalueRef::bind(&mut (*result)))).cast();
                (__p).write((*first).clone());
                __p
            };
        }
        {
            result.prefix_inc();
            &(first.prefix_inc())
        };
    }
    constructed.done = true;
    return result;
}
pub unsafe fn uninitialized_copy_n_9(
    mut first: *const libc::c_char,
    mut n: i32,
    mut result: *mut i32,
) -> *mut i32 {
    object!(
        constructed,
        cpp2rust_library_ConstructedRange_int_ptr_::constructor_1(LvalueRef::bind(&mut result))
    );
    'loop_: while ((n) > (0)) {
        'for_body: {
            {
                let __p: *mut i32 = (raw_address_13(LvalueRef::bind(&mut (*result)))).cast();
                (__p).write(((*first) as i32));
                __p
            };
        }
        {
            {
                result.prefix_inc();
                &(first.prefix_inc())
            };
            n.prefix_dec()
        };
    }
    constructed.done = true;
    return result;
}
pub unsafe fn uninitialized_fill_n_4(
    mut first: *mut T,
    mut n: i32,
    x: LvalueRef<Const<T>>,
) -> *mut T {
    let x = (x.as_ptr() as *const T);
    object!(
        constructed,
        cpp2rust_library_ConstructedRange_T_ptr_::constructor_1(LvalueRef::bind(&mut first))
    );
    'loop_: while ((n) > (0)) {
        'for_body: {
            {
                let __p: *mut T = (raw_address_12(LvalueRef::bind(&mut (*first)))).cast();
                (__p).write((*x).clone());
                __p
            };
        }
        {
            first.prefix_inc();
            n.prefix_dec()
        };
    }
    constructed.done = true;
    return first;
}
pub unsafe fn uninitialized_default_construct_n_7(mut first: *mut T, mut n: i32) -> *mut T {
    object!(
        constructed,
        cpp2rust_library_ConstructedRange_T_ptr_::constructor_1(LvalueRef::bind(&mut first))
    );
    'loop_: while ((n) > (0)) {
        'for_body: {
            {
                let __p: *mut T = (raw_address_12(LvalueRef::bind(&mut (*first)))).cast();
                T::constructor_1(__p, c"d".as_ptr());
                __p
            };
        }
        {
            first.prefix_inc();
            n.prefix_dec()
        };
    }
    constructed.done = true;
    return first;
}
pub unsafe fn uninitialized_value_construct_8(mut first: *mut i32, mut last: *mut i32) {
    object!(
        constructed,
        cpp2rust_library_ConstructedRange_int_ptr_::constructor_1(LvalueRef::bind(&mut first))
    );
    'loop_: while ((first) != (last)) {
        'for_body: {
            {
                let __p: *mut i32 = (raw_address_13(LvalueRef::bind(&mut (*first)))).cast();
                (__p).write(0_i32);
                __p
            };
        }
        first.prefix_inc();
    }
    constructed.done = true;
}
pub unsafe fn uninitialized_move_n_6(
    __return: *mut (*mut T, *mut T),
    mut first: *mut T,
    mut n: i32,
    mut result: *mut T,
) {
    object!(
        constructed,
        cpp2rust_library_ConstructedRange_T_ptr_::constructor_1(LvalueRef::bind(&mut result))
    );
    'loop_: while ((n) > (0)) {
        'for_body: {
            {
                let __p: *mut T = (raw_address_12(LvalueRef::bind(&mut (*result)))).cast();
                (__p).write((*first).clone());
                __p
            };
        }
        {
            {
                result.prefix_inc();
                &(first.prefix_inc())
            };
            n.prefix_dec()
        };
    }
    constructed.done = true;
    __return.write(((first), (result)));
    return;
}
pub unsafe fn destroy_at_1(mut location: *mut T) {
    destroy_object_15(location);
}
pub unsafe fn destroy_at_11(mut location: *mut Vec<libc::c_char>) {
    destroy_object_17(location);
}
pub unsafe fn destroy_3(mut first: *mut T, mut last: *mut T) {
    'loop_: while ((first) != (last)) {
        'for_body: {
            destroy_object_15((&mut (*first) as *mut T));
        }
        first.prefix_inc();
    }
}
pub unsafe fn destroy_n_5(mut first: *mut T, mut n: i32) -> *mut T {
    'loop_: while ((n) > (0)) {
        'for_body: {
            destroy_object_15((&mut (*first) as *mut T));
        }
        {
            &(first.prefix_inc());
            n.prefix_dec()
        };
    }
    return first;
}
pub unsafe fn construct_at_0(mut location: *mut T, args: *const [libc::c_char; 2]) -> *mut T {
    {
        return {
            let __p: *mut T = (raw_address_12(LvalueRef::bind(&mut (*location)))).cast();
            T::constructor_1(__p, (*args).as_ptr());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_10(
    mut location: *mut Vec<libc::c_char>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<libc::c_char>,
) -> *mut Vec<libc::c_char> {
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut libc::c_char);
    {
        return {
            let __p: *mut Vec<libc::c_char> =
                (raw_address_14(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(
                vec![(*args_2); ((*args_1) as usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>(),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_init_globals() {}
