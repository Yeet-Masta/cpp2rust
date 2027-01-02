#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Plain {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Counted {
    __empty: EmptyObject,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_1)).prefix_inc();
    }
}
impl Destructible for Counted {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Counted;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_1)).prefix_dec();
    }
}
pub static mut live_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Stack_int_ {
    pub data: [i32; 4],
    pub size: i32,
}
impl Stack_int_ {
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Stack_int_;
        _ = &mut (*this).data[(*(*this).size.prefix_dec()) as usize];
    }
    pub unsafe fn pop_through_pointer(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Stack_int_;
        _ = (*this)
            .data
            .as_mut_ptr()
            .offset((*(*this).size.prefix_dec()) as isize);
    }
    pub unsafe fn next(this: LvalueRef<Self>, calls: LvalueRef<i32>) -> *mut i32 {
        let this = this.as_ptr() as *mut Stack_int_;
        let calls = calls.as_ptr() as *mut i32;
        (*calls).prefix_inc();
        return &mut (*this).data[(0) as usize] as *mut i32;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Stack_int_ {
    fn default() -> Self {
        unsafe {
            Stack_int_ {
                data: [0_i32; 4],
                size: 4,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Stack_double_ {
    pub data: [f64; 4],
    pub size: i32,
}
impl Stack_double_ {
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Stack_double_;
        _ = &mut (*this).data[(*(*this).size.prefix_dec()) as usize];
    }
    pub unsafe fn pop_through_pointer(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Stack_double_;
        _ = (*this)
            .data
            .as_mut_ptr()
            .offset((*(*this).size.prefix_dec()) as isize);
    }
    pub unsafe fn next(this: LvalueRef<Self>, calls: LvalueRef<i32>) -> *mut f64 {
        let this = this.as_ptr() as *mut Stack_double_;
        let calls = calls.as_ptr() as *mut i32;
        (*calls).prefix_inc();
        return &mut (*this).data[(0) as usize] as *mut f64;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Stack_double_ {
    fn default() -> Self {
        unsafe {
            Stack_double_ {
                data: [0_f64; 4],
                size: 4,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Stack_int_ptr_ {
    pub data: [*mut i32; 4],
    pub size: i32,
}
impl Stack_int_ptr_ {
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Stack_int_ptr_;
        _ = &mut (*this).data[(*(*this).size.prefix_dec()) as usize];
    }
    pub unsafe fn pop_through_pointer(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Stack_int_ptr_;
        _ = (*this)
            .data
            .as_mut_ptr()
            .offset((*(*this).size.prefix_dec()) as isize);
    }
    pub unsafe fn next(this: LvalueRef<Self>, calls: LvalueRef<i32>) -> *mut *mut i32 {
        let this = this.as_ptr() as *mut Stack_int_ptr_;
        let calls = calls.as_ptr() as *mut i32;
        (*calls).prefix_inc();
        return &mut (*this).data[(0) as usize] as *mut *mut i32;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Stack_int_ptr_ {
    fn default() -> Self {
        unsafe {
            Stack_int_ptr_ {
                data: [std::ptr::null_mut(); 4],
                size: 4,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Stack_Plain_ {
    pub data: [Plain; 4],
    pub size: i32,
}
impl Stack_Plain_ {
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Stack_Plain_;
        _ = &mut (*this).data[(*(*this).size.prefix_dec()) as usize];
    }
    pub unsafe fn pop_through_pointer(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Stack_Plain_;
        _ = (*this)
            .data
            .as_mut_ptr()
            .offset((*(*this).size.prefix_dec()) as isize);
    }
    pub unsafe fn next(this: LvalueRef<Self>, calls: LvalueRef<i32>) -> *mut Plain {
        let this = this.as_ptr() as *mut Stack_Plain_;
        let calls = calls.as_ptr() as *mut i32;
        (*calls).prefix_inc();
        return &mut (*this).data[(0) as usize] as *mut Plain;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Stack_Plain_ {
    fn default() -> Self {
        unsafe {
            Stack_Plain_ {
                data: [<Plain>::default(); 4],
                size: 4,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Stack_Counted_ {
    pub data: [Counted; 4],
    pub size: i32,
}
impl Stack_Counted_ {
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Stack_Counted_;
        <Counted as Destructible>::destroy(LvalueRef::bind(
            &raw mut (*this).data[(*(*this).size.prefix_dec()) as usize],
        ));
    }
    pub unsafe fn pop_through_pointer(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Stack_Counted_;
        <Counted as Destructible>::destroy(LvalueRef::bind(
            &raw mut (*((*this)
                .data
                .as_mut_ptr()
                .offset((*(*this).size.prefix_dec()) as isize))),
        ));
    }
    pub unsafe fn next(this: LvalueRef<Self>, calls: LvalueRef<i32>) -> *mut Counted {
        let this = this.as_ptr() as *mut Stack_Counted_;
        let calls = calls.as_ptr() as *mut i32;
        (*calls).prefix_inc();
        return &mut (*this).data[(0) as usize] as *mut Counted;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        for __tmp_0 in 0..4 {
            Counted::constructor_1(&raw mut (*&raw mut (*this).data)[__tmp_0]);
        }
        (&raw mut (*this).size).write(4);
    }
}
pub unsafe fn test_2(mut name: *const libc::c_char) {
    let mut stack: *mut Stack_int_ =
        Box::leak(Box::<Stack_int_>::new(<Stack_int_>::default())) as *mut Stack_int_;
    Stack_int_::pop(LvalueRef::bind(&raw mut (*stack)));
    Stack_int_::pop_through_pointer(LvalueRef::bind(&raw mut (*stack)));
    let mut calls: i32 = 0;
    _ = Stack_int_::next(
        LvalueRef::bind(&raw mut (*stack)),
        LvalueRef::bind(&mut calls),
    );
    _ = Stack_int_::next(
        LvalueRef::bind(&raw mut (*stack)),
        LvalueRef::bind(&mut calls),
    );
    {
        if (calls) > (1) {
            Stack_int_::pop(LvalueRef::bind(&raw mut (*stack)));
        } else {
            Stack_int_::pop_through_pointer(LvalueRef::bind(&raw mut (*stack)));
        }
    };
    libc::printf(
        c"%s %d %d\n".as_ptr() as *const libc::c_char,
        name,
        (*stack).size,
        calls,
    );
    let mut last: *mut i32 = &mut (*stack).data[(2) as usize] as *mut i32;
    _ = last.postfix_inc();
    _ = {
        calls.prefix_inc();
        last.postfix_dec()
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((last) == (&mut (*stack).data[(2) as usize] as *mut i32)) as i32,
        calls,
    );
}
pub unsafe fn test_3(mut name: *const libc::c_char) {
    let mut stack: *mut Stack_double_ =
        Box::leak(Box::<Stack_double_>::new(<Stack_double_>::default())) as *mut Stack_double_;
    Stack_double_::pop(LvalueRef::bind(&raw mut (*stack)));
    Stack_double_::pop_through_pointer(LvalueRef::bind(&raw mut (*stack)));
    let mut calls: i32 = 0;
    _ = Stack_double_::next(
        LvalueRef::bind(&raw mut (*stack)),
        LvalueRef::bind(&mut calls),
    );
    _ = Stack_double_::next(
        LvalueRef::bind(&raw mut (*stack)),
        LvalueRef::bind(&mut calls),
    );
    {
        if (calls) > (1) {
            Stack_double_::pop(LvalueRef::bind(&raw mut (*stack)));
        } else {
            Stack_double_::pop_through_pointer(LvalueRef::bind(&raw mut (*stack)));
        }
    };
    libc::printf(
        c"%s %d %d\n".as_ptr() as *const libc::c_char,
        name,
        (*stack).size,
        calls,
    );
    let mut last: *mut f64 = &mut (*stack).data[(2) as usize] as *mut f64;
    _ = last.postfix_inc();
    _ = {
        calls.prefix_inc();
        last.postfix_dec()
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((last) == (&mut (*stack).data[(2) as usize] as *mut f64)) as i32,
        calls,
    );
}
pub unsafe fn test_4(mut name: *const libc::c_char) {
    let mut stack: *mut Stack_int_ptr_ =
        Box::leak(Box::<Stack_int_ptr_>::new(<Stack_int_ptr_>::default())) as *mut Stack_int_ptr_;
    Stack_int_ptr_::pop(LvalueRef::bind(&raw mut (*stack)));
    Stack_int_ptr_::pop_through_pointer(LvalueRef::bind(&raw mut (*stack)));
    let mut calls: i32 = 0;
    _ = Stack_int_ptr_::next(
        LvalueRef::bind(&raw mut (*stack)),
        LvalueRef::bind(&mut calls),
    );
    _ = Stack_int_ptr_::next(
        LvalueRef::bind(&raw mut (*stack)),
        LvalueRef::bind(&mut calls),
    );
    {
        if (calls) > (1) {
            Stack_int_ptr_::pop(LvalueRef::bind(&raw mut (*stack)));
        } else {
            Stack_int_ptr_::pop_through_pointer(LvalueRef::bind(&raw mut (*stack)));
        }
    };
    libc::printf(
        c"%s %d %d\n".as_ptr() as *const libc::c_char,
        name,
        (*stack).size,
        calls,
    );
    let mut last: *mut *mut i32 = &mut (*stack).data[(2) as usize] as *mut *mut i32;
    _ = last.postfix_inc();
    _ = {
        calls.prefix_inc();
        last.postfix_dec()
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((last) == (&mut (*stack).data[(2) as usize] as *mut *mut i32)) as i32,
        calls,
    );
}
pub unsafe fn test_5(mut name: *const libc::c_char) {
    let mut stack: *mut Stack_Plain_ =
        Box::leak(Box::<Stack_Plain_>::new(<Stack_Plain_>::default())) as *mut Stack_Plain_;
    Stack_Plain_::pop(LvalueRef::bind(&raw mut (*stack)));
    Stack_Plain_::pop_through_pointer(LvalueRef::bind(&raw mut (*stack)));
    let mut calls: i32 = 0;
    _ = Stack_Plain_::next(
        LvalueRef::bind(&raw mut (*stack)),
        LvalueRef::bind(&mut calls),
    );
    _ = Stack_Plain_::next(
        LvalueRef::bind(&raw mut (*stack)),
        LvalueRef::bind(&mut calls),
    );
    {
        if (calls) > (1) {
            Stack_Plain_::pop(LvalueRef::bind(&raw mut (*stack)));
        } else {
            Stack_Plain_::pop_through_pointer(LvalueRef::bind(&raw mut (*stack)));
        }
    };
    libc::printf(
        c"%s %d %d\n".as_ptr() as *const libc::c_char,
        name,
        (*stack).size,
        calls,
    );
    let mut last: *mut Plain = &mut (*stack).data[(2) as usize] as *mut Plain;
    _ = last.postfix_inc();
    _ = {
        calls.prefix_inc();
        last.postfix_dec()
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((last) == (&mut (*stack).data[(2) as usize] as *mut Plain)) as i32,
        calls,
    );
}
pub unsafe fn test_6(mut name: *const libc::c_char) {
    let mut stack: *mut Stack_Counted_ = {
        let __p: *mut Stack_Counted_ = Box::leak(Box::new(<Stack_Counted_>::zero_init()));
        Stack_Counted_::constructor_1(__p);
        __p
    };
    Stack_Counted_::pop(LvalueRef::bind(&raw mut (*stack)));
    Stack_Counted_::pop_through_pointer(LvalueRef::bind(&raw mut (*stack)));
    let mut calls: i32 = 0;
    <Counted as Destructible>::destroy(LvalueRef::bind(
        &raw mut (*Stack_Counted_::next(
            LvalueRef::bind(&raw mut (*stack)),
            LvalueRef::bind(&mut calls),
        )),
    ));
    <Counted as Destructible>::destroy(LvalueRef::bind(
        &raw mut (*Stack_Counted_::next(
            LvalueRef::bind(&raw mut (*stack)),
            LvalueRef::bind(&mut calls),
        )),
    ));
    {
        if (calls) > (1) {
            Stack_Counted_::pop(LvalueRef::bind(&raw mut (*stack)));
        } else {
            Stack_Counted_::pop_through_pointer(LvalueRef::bind(&raw mut (*stack)));
        }
    };
    libc::printf(
        c"%s %d %d\n".as_ptr() as *const libc::c_char,
        name,
        (*stack).size,
        calls,
    );
    let mut last: *mut Counted = &mut (*stack).data[(2) as usize] as *mut Counted;
    <Counted as Destructible>::destroy(LvalueRef::bind(&raw mut (*(last.postfix_inc()))));
    <Counted as Destructible>::destroy(LvalueRef::bind(
        &raw mut (*{
            calls.prefix_inc();
            last.postfix_dec()
        }),
    ));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((last) == (&mut (*stack).data[(2) as usize] as *mut Counted)) as i32,
        calls,
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_2(c"int".as_ptr());
    test_3(c"double".as_ptr());
    test_4(c"pointer".as_ptr());
    test_5(c"struct".as_ptr());
    test_6(c"counted".as_ptr());
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut live_1),
    );
    let mut numbers: [i32; 3] = [1, 2, 3];
    let mut p: *mut i32 = numbers.as_mut_ptr();
    destroy_at_7(p.postfix_inc());
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, *p);
    0
}
pub unsafe fn destroy_object_8(mut location: *mut i32) {
    {}
}
pub unsafe fn destroy_at_7(mut location: *mut i32) {
    destroy_object_8(location);
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const live_1);
}
