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
pub struct Tag_ {
    __empty: u8,
}
pub unsafe fn operator_new_0(
    mut _a0: usize,
    _a1: LvalueRef<Const<Tag_>>,
    mut p: *mut ::libc::c_void,
) -> *mut ::libc::c_void {
    let _a1 = (_a1.as_ptr() as *const Tag_);
    return p;
}
pub unsafe fn operator_delete_1(
    mut _a0: *mut ::libc::c_void,
    _a1: LvalueRef<Const<Tag_>>,
    mut _a2: *mut ::libc::c_void,
) {
    let _a1 = (_a1.as_ptr() as *const Tag_);
}
#[repr(C, align(16))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Arena {
    pub data: [libc::c_char; 1024],
    pub used: usize,
}
impl Arena {
    pub unsafe fn take(this: LvalueRef<Self>, mut n: usize) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut Arena);
        let mut p: *mut ::libc::c_void =
            ((*this).data.as_mut_ptr().offset(((*this).used) as isize) as *mut ::libc::c_void);
        (*this).used = ((*this).used).wrapping_add(
            (((n).wrapping_add(15_usize)).wrapping_div(16_usize)).wrapping_mul(16_usize),
        );
        return p;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Arena {
    fn default() -> Self {
        unsafe {
            Arena {
                data: [(0 as libc::c_char); 1024],
                used: 0_usize,
            }
        }
    }
}
pub unsafe fn operator_new_2(mut n: usize, a: LvalueRef<Arena>) -> *mut ::libc::c_void {
    let a = (a.as_ptr() as *mut Arena);
    libc::printf(c"arena %zu\n".as_ptr() as *const libc::c_char, (n));
    return Arena::take(LvalueRef::bind(&raw mut (*a)), n);
}
pub unsafe fn operator_new_arr_3(mut n: usize, a: LvalueRef<Arena>) -> *mut ::libc::c_void {
    let a = (a.as_ptr() as *mut Arena);
    libc::printf(c"arena[] %zu\n".as_ptr() as *const libc::c_char, (n));
    return Arena::take(LvalueRef::bind(&raw mut (*a)), n);
}
pub unsafe fn operator_delete_4(mut _a0: *mut ::libc::c_void, _a1: LvalueRef<Arena>) {
    let _a1 = (_a1.as_ptr() as *mut Arena);
}
pub unsafe fn operator_delete_arr_5(mut _a0: *mut ::libc::c_void, _a1: LvalueRef<Arena>) {
    let _a1 = (_a1.as_ptr() as *mut Arena);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Counted {
    pub x: i32,
    pub y: i32,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).x).write(v);
        (&raw mut (*this).y).write(((v) * (2)));
    }
    pub unsafe fn operator_new(mut n: usize) -> *mut ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_6)).prefix_inc();
        libc::printf(c"new %zu\n".as_ptr() as *const libc::c_char, (n));
        return c_malloc((n));
    }
    pub unsafe fn operator_delete(mut p: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_6)).prefix_dec();
        libc::printf(c"delete\n".as_ptr() as *const libc::c_char);
        c_free((p));
    }
}
impl Destructible for Counted {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Counted);
        libc::printf(c"~%d\n".as_ptr() as *const libc::c_char, ((*this).x));
    }
}
pub static mut live_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Derived {
    pub __base: Counted,
    pub d: f64,
}
impl Derived {
    pub unsafe fn constructor_1(this: *mut Self) {
        Counted::constructor_1(&raw mut (*this).__base, 7);
        (&raw mut (*this).d).write(1.5_f64);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Node {
    pub v: i32,
    pub next: *mut Node,
}
pub unsafe fn make_7() -> *mut Node {
    let mut p: *mut Node = ((c_malloc((::std::mem::size_of::<Node>()))) as *mut Node);
    {
        temporary!(__tmp_0: Tag_ = ZeroInitialization::zero_init());
        {
            let __m = ({
                temporary!(__tmp_0 = <Tag_>::default());
                operator_new_0(
                    16_usize,
                    LvalueRef::bind(&mut __tmp_0),
                    (p as *mut ::libc::c_void),
                )
            });
            let __p = (__m as *mut Node);
            (__p).write(<Node>::default());
            __p
        }
    };
    return p;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: *mut Node = make_7();
    (*n).v = 3;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((*n).v),
        ((((*n).next).is_null()) as i32),
    );
    c_free((n as *mut ::libc::c_void));
    let mut a: Arena = <Arena>::default();
    let mut m: *mut Node = {
        let __m = operator_new_2(16_usize, LvalueRef::bind(&mut a));
        let __p = (__m as *mut Node);
        (__p).write(Node {
            v: 4,
            next: std::ptr::null_mut(),
        });
        __p
    };
    let mut k: *mut Node = {
        let __m = operator_new_2(16_usize, LvalueRef::bind(&mut a));
        let __p = (__m as *mut Node);
        (__p).write(Node { v: 5, next: m });
        __p
    };
    libc::printf(
        c"%d %d %zu\n".as_ptr() as *const libc::c_char,
        ((*k).v),
        ((*(*k).next).v),
        (a.used),
    );
    let mut q: *mut i32 = {
        let __n = (4_usize) as usize;
        let __m = operator_new_arr_3((__n * 4), LvalueRef::bind(&mut a));
        let __first = (__m as *mut i32);
        {
            let __p = __first.clone().offset(0 as isize);
            (__p).write(1);
        }
        {
            let __p = __first.clone().offset(1 as isize);
            (__p).write(2);
        }
        {
            let __p = __first.clone().offset(2 as isize);
            (__p).write(3);
        }
        {
            let __p = __first.clone().offset(3 as isize);
            (__p).write(4);
        }
        for __i in 4..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p).write(0_i32);
        }
        (__m as *mut i32)
    };
    libc::printf(
        c"%d %zu\n".as_ptr() as *const libc::c_char,
        (*q.offset((3) as isize)),
        (a.used),
    );
    let mut c: *mut Counted = {
        let __m = Counted::operator_new(8_usize);
        let __p = (__m as *mut Counted);
        Counted::constructor_1(__p, 9);
        __p
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((*c).y),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_6)),
    );
    {
        let __p = c;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            Counted::operator_delete((__p as *mut ::libc::c_void));
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_6)),
    );
    let mut d: *mut Derived = {
        let __m = Counted::operator_new(16_usize);
        let __p = (__m as *mut Derived);
        Derived::constructor_1(__p);
        __p
    };
    libc::printf(c"%g\n".as_ptr() as *const libc::c_char, ((*d).d));
    {
        let __p = d;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(0)));
            Counted::operator_delete((__p as *mut ::libc::c_void));
        }
    };
    let mut g: *mut Counted = {
        let __p: *mut Counted = Box::leak(Box::new(<Counted>::zero_init()));
        Counted::constructor_1(__p, 1);
        __p
    };
    {
        let __p = g;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut z: *mut i32 = (Box::leak(Box::new(3)) as *mut i32);
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*z));
    {
        let __p = z;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const live_6);
}
