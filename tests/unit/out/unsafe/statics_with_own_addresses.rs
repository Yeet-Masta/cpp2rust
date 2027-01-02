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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Self_ {
    pub p: *mut Self_,
}
impl Self_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Self_;
        return (((*this).p)
            == (&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut self_0))
                as *mut Self_)) as i32;
    }
}
impl Default for Self_ {
    fn default() -> Self {
        unsafe {
            Self_ {
                p: (&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut self_0))
                    as *mut Self_),
            }
        }
    }
}
pub static mut self_0: std::cell::LazyCell<Box<Self_>> =
    std::cell::LazyCell::new(|| unsafe { Box::new(ZeroInitialization::zero_init()) });
unsafe fn __init_self_0() {
    (&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut self_0)))
        .write(<Self_>::default());
}
pub static mut other_1: std::cell::LazyCell<Box<Self_>> =
    std::cell::LazyCell::new(|| unsafe { Box::new(<Self_>::default()) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Ring {
    pub next: *mut Ring,
    pub prev: *mut Ring,
    pub n: i32,
}
impl Ring {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        (&raw mut (*this).next).write(this);
        (&raw mut (*this).prev).write(this);
        (&raw mut (*this).n).write(n);
    }
    pub unsafe fn add(this: LvalueRef<Self>, r: LvalueRef<Ring>) {
        let this = this.as_ptr() as *mut Ring;
        let r = r.as_ptr() as *mut Ring;
        (*r).next = (*this).next;
        (*r).prev = this;
        (*(*this).next).prev = r;
        (*this).next = r;
    }
}
pub static mut head_2: std::cell::LazyCell<Box<Ring>> =
    std::cell::LazyCell::new(|| unsafe { Box::new(ZeroInitialization::zero_init()) });
unsafe fn __init_head_2() {
    Ring::constructor_1(
        &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut head_2)),
        0,
    );
}
pub static mut tail_3: std::cell::LazyCell<Box<Ring>> =
    std::cell::LazyCell::new(|| unsafe { Box::new(ZeroInitialization::zero_init()) });
unsafe fn __init_tail_3() {
    Ring::constructor_1(
        &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut tail_3)),
        9,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder {
    __empty: EmptyObject,
}
pub static mut ring_4: std::cell::LazyCell<Box<Ring>> =
    std::cell::LazyCell::new(|| unsafe { Box::new(ZeroInitialization::zero_init()) });
unsafe fn __init_ring_4() {
    Ring::constructor_1(
        &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut ring_4)),
        3,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Link {
    pub to: *mut Link,
}
pub static mut a_6: std::cell::LazyCell<Link> = std::cell::LazyCell::new(|| unsafe {
    Link {
        to: (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut b_5)) as *mut Link),
    }
});
pub static mut b_5: std::cell::LazyCell<Link> =
    std::cell::LazyCell::new(|| unsafe { unsafe { <Link>::zero_init() } });
unsafe fn __init_b_5() {
    {
        (&raw mut (*(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut b_5)))).to)
            .write(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_6)) as *mut Link);
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        Self_::id(LvalueRef::bind(
            &raw const (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut self_0)),
        )),
        Self_::id(LvalueRef::bind(
            &raw const (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut other_1)),
        )),
        (((*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut other_1)).p)
            == (&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut self_0))
                as *mut Self_)) as i32,
    );
    object!(x, Ring::constructor_1(1));
    object!(y, Ring::constructor_1(2));
    Ring::add(
        LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut head_2))),
        LvalueRef::bind(&mut x),
    );
    Ring::add(
        LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut head_2))),
        LvalueRef::bind(&mut y),
    );
    {
        let mut r: *mut Ring = (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut head_2)).next;
        'loop_: while (r)
            != (&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut head_2))
                as *mut Ring)
        {
            'for_body: {
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (*r).n);
            }
            r = (*r).next;
        }
    }
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (((*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut tail_3)).next)
            == (&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut tail_3))
                as *mut Ring)) as i32,
        (*(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut ring_4)).prev).n,
        (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut a_6)).to).to)
            == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_6)) as *mut Link))
            as i32,
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(*(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut local_7)).next).prev).n,
    );
    0
}
static mut local_7: std::cell::LazyCell<Box<Ring>> =
    std::cell::LazyCell::new(|| unsafe { Box::new(ZeroInitialization::zero_init()) });
unsafe fn __init_local_7() {
    Ring::constructor_1(
        &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut local_7)),
        5,
    );
}
pub unsafe fn __cpp2rust_init_globals() {
    __init_self_0();
    __init_head_2();
    __init_tail_3();
    __init_ring_4();
    __init_b_5();
    __init_local_7();
    std::cell::LazyCell::force(&*&raw const self_0);
    std::cell::LazyCell::force(&*&raw const other_1);
    std::cell::LazyCell::force(&*&raw const head_2);
    std::cell::LazyCell::force(&*&raw const tail_3);
    std::cell::LazyCell::force(&*&raw const ring_4);
    std::cell::LazyCell::force(&*&raw const a_6);
    std::cell::LazyCell::force(&*&raw const b_5);
}
