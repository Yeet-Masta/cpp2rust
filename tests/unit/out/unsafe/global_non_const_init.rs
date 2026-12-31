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
pub unsafe fn next_0() -> i32 {
    return (*(*libcc2rs::LazyStatic::get(&raw mut counter_1)).prefix_inc());
}
static mut counter_1: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0 });
pub unsafe fn marker_2(mut tag: u8) -> u8 {
    return ((((tag as i32) << (3)) | (2)) as u8);
}
pub static mut signature_3: libcc2rs::LazyStatic<[u8; 3]> =
    libcc2rs::LazyStatic::new(|| unsafe { [marker_2(1_u8), 4_u8, (('B' as libc::c_char) as u8)] });
pub static mut single_4: libcc2rs::LazyStatic<u8> =
    libcc2rs::LazyStatic::new(|| unsafe { marker_2(2_u8) });
pub static mut from_call_5: libcc2rs::LazyStatic<i32> =
    libcc2rs::LazyStatic::new(|| unsafe { next_0() });
pub static mut depends_on_call_6: libcc2rs::LazyStatic<i32> =
    libcc2rs::LazyStatic::new(|| unsafe {
        ((*libcc2rs::LazyStatic::get(&raw mut from_call_5)) + (1))
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Ctor {
    pub v: i32,
}
impl Ctor {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut x: i32) {
        (&raw mut (*this).v).write(x);
    }
}
impl Default for Ctor {
    fn default() -> Self {
        unsafe { Ctor { v: next_0() } }
    }
}
pub static mut default_ctor_7: libcc2rs::LazyStatic<Ctor> =
    libcc2rs::LazyStatic::new(|| unsafe { <Ctor>::default() });
pub static mut arg_ctor_8: libcc2rs::LazyStatic<Ctor> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let mut __v: Ctor = ZeroInitialization::zero_init();
        Ctor::constructor_2(&raw mut __v, 7);
        __v
    }
});
pub static mut str_9: libcc2rs::LazyStatic<Vec<libc::c_char>> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: Vec<libc::c_char> = std::slice::from_raw_parts(
                (c"abc".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec();
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut str_9,
                )))
            });
            __static
        }
    });
pub static mut inline_member_11: libcc2rs::LazyStatic<Ctor> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let mut __v: Ctor = ZeroInitialization::zero_init();
            Ctor::constructor_2(&raw mut __v, 5);
            __v
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder {
    __empty: u8,
}
pub static mut member_10: libcc2rs::LazyStatic<i32> =
    libcc2rs::LazyStatic::new(|| unsafe { next_0() });
pub unsafe fn local_static_12() -> i32 {
    libcc2rs::LazyStatic::get(&raw mut once_13);
    libcc2rs::LazyStatic::get(&raw mut local_ctor_14);
    return ((*libcc2rs::LazyStatic::get(&raw mut once_13))
        + ((*libcc2rs::LazyStatic::get(&raw mut local_ctor_14)).v));
}
static mut once_13: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { next_0() });
static mut local_ctor_14: libcc2rs::LazyStatic<Ctor> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let mut __v: Ctor = ZeroInitialization::zero_init();
        Ctor::constructor_2(&raw mut __v, 3);
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Singleton {
    pub hits: i32,
}
impl Singleton {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn instance() -> LvalueRef<Singleton> {
        libcc2rs::LazyStatic::get(&raw mut s_15);
        return LvalueRef::bind(&mut (*libcc2rs::LazyStatic::get(&raw mut s_15)));
    }
}
impl Default for Singleton {
    fn default() -> Self {
        unsafe { Singleton { hits: 0 } }
    }
}
static mut s_15: libcc2rs::LazyStatic<Singleton> =
    libcc2rs::LazyStatic::new(|| unsafe { <Singleton>::default() });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!((((*libcc2rs::LazyStatic::get(&raw mut signature_3))[(0) as usize] as i32) == (10)));
    assert!((((*libcc2rs::LazyStatic::get(&raw mut signature_3))[(1) as usize] as i32) == (4)));
    assert!((((*libcc2rs::LazyStatic::get(&raw mut single_4)) as i32) == (18)));
    assert!(((*libcc2rs::LazyStatic::get(&raw mut from_call_5)) == (1)));
    assert!(((*libcc2rs::LazyStatic::get(&raw mut depends_on_call_6)) == (2)));
    assert!((((*libcc2rs::LazyStatic::get(&raw mut default_ctor_7)).v) == (2)));
    assert!((((*libcc2rs::LazyStatic::get(&raw mut arg_ctor_8)).v) == (7)));
    assert!(
        ((*libcc2rs::LazyStatic::get(&raw mut str_9)) == {
            std::slice::from_raw_parts(
                (c"abc".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    assert!(((*libcc2rs::LazyStatic::get(&raw mut member_10)) == (3)));
    assert!((((*libcc2rs::LazyStatic::get(&raw mut inline_member_11)).v) == (5)));
    assert!(((local_static_12()) == (7)));
    assert!(((local_static_12()) == (7)));
    (*((Singleton::instance()).as_ptr() as *mut Singleton))
        .hits
        .postfix_inc();
    (*((Singleton::instance()).as_ptr() as *mut Singleton))
        .hits
        .postfix_inc();
    assert!((((*((Singleton::instance()).as_ptr() as *mut Singleton)).hits) == (2)));
    assert!(
        (((Singleton::instance()).as_ptr() as *mut Singleton)
            == ((Singleton::instance()).as_ptr() as *mut Singleton))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut signature_3);
    libcc2rs::LazyStatic::get(&raw mut single_4);
    libcc2rs::LazyStatic::get(&raw mut from_call_5);
    libcc2rs::LazyStatic::get(&raw mut depends_on_call_6);
    libcc2rs::LazyStatic::get(&raw mut default_ctor_7);
    libcc2rs::LazyStatic::get(&raw mut arg_ctor_8);
    libcc2rs::LazyStatic::get(&raw mut str_9);
    libcc2rs::LazyStatic::get(&raw mut inline_member_11);
    libcc2rs::LazyStatic::get(&raw mut member_10);
}
