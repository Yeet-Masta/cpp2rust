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
pub struct Thing {
    pub x: i32,
}
impl Thing {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn used(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Thing;
        return (*this).x;
    }
}
impl Default for Thing {
    fn default() -> Self {
        unsafe { Thing { x: 1 } }
    }
}
pub unsafe fn unused_2(t: LvalueRef<Thing>) -> i32 {
    let t = t.as_ptr() as *mut Thing;
    object!(u, Thing::constructor_2(1, 2));
    Thing::operator_call(LvalueRef::bind(&raw mut (*t)), 3);
    release_3(std::ptr::null_mut());
    return ((((missing_4(
        *std::cell::LazyCell::force_mut(&mut *&raw mut absent_0),
        (*libcc2rs::get_lazy(&raw mut names_1))[(1) as usize],
    )) + (Thing::lost(LvalueRef::bind(&raw const (*t)), 2)))
        + (Thing::make().x))
        + (Thing::gone_5_int(LvalueRef::bind(&raw mut (*t)), 1)))
        + (never_5(4));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Box_int_ {
    pub t: i32,
}
impl Box_int_ {
    pub unsafe fn go(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Box_int_;
        return {
            let _arg0: i32 = (*this).t;
            Box_int_::hidden(LvalueRef::bind(this), _arg0)
        };
    }
}
pub unsafe fn also_6(b: LvalueRef<Box_int_>) -> i32 {
    let b = b.as_ptr() as *mut Box_int_;
    return Box_int_::go(LvalueRef::bind(&raw mut (*b)));
}
pub fn main() {
    let mut args: Vec<Vec<u8>> = std::env::args()
        .map(|arg| arg.as_bytes().to_vec())
        .collect();
    args.iter_mut().for_each(|v| v.push(0));
    let mut argv: Vec<*mut libc::c_char> = args
        .iter()
        .map(|arg| arg.as_ptr() as *mut libc::c_char)
        .collect();
    argv.push(::std::ptr::null_mut());
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0((argv.len() - 1) as i32, argv.as_mut_ptr()) as i32)
    }
}
unsafe fn main_0(mut argc: i32, mut _a1: *mut *mut libc::c_char) -> i32 {
    let mut t: Thing = <Thing>::default();
    if (argc) > (50) {
        let mut b: Box_int_ = Box_int_ { t: 1 };
    }
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        Thing::used(LvalueRef::bind(&raw const t)),
    );
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Full {
    pub v: i32,
}
impl Full {}
impl Destructible for Full {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Full;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Deep {
    pub __base: Thing,
}
impl Deep {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Deep>>) {
        let o = o.as_ptr() as *const Deep;
        (&raw mut (*this).__base).write((*o).__base);
    }
}
impl Default for Deep {
    fn default() -> Self {
        unsafe {
            Deep {
                __base: <Thing>::default(),
            }
        }
    }
}
pub unsafe fn third_9() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut full_7)).v)
        + ((*libcc2rs::get_lazy(&raw mut fulls_8))[(1) as usize].v);
}
pub unsafe fn fourth_10() -> i32 {
    let mut d: Deep = <Deep>::default();
    d.__base.x = 7;
    object!(e, Deep::constructor_2(LvalueRef::bind(&d)));
    return e.__base.x;
}
pub static mut fn_11: std::cell::LazyCell<Option<unsafe fn(i32, *const libc::c_char) -> i32>> =
    std::cell::LazyCell::new(|| unsafe {
        Some(missing_4 as unsafe fn(i32, *const libc::c_char) -> i32)
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Holder_refmissing_ {
    __empty: EmptyObject,
}
pub unsafe fn held_12() -> Option<unsafe fn(i32, *const libc::c_char) -> i32> {
    return *std::cell::LazyCell::force_mut(&mut *&raw mut fn_11);
}
impl Box_int_ {
    pub unsafe fn hidden(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        unreachable!("Box<int>::hidden is never defined")
    }
}
impl Thing {
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: i32, mut _a1: i32) {
        unreachable!("Thing::Thing is never defined")
    }
}
impl Thing {
    pub unsafe fn gone_5_int(this: LvalueRef<Self>, mut t: i32) -> i32 {
        unreachable!("Thing::gone is never defined")
    }
}
impl Thing {
    pub unsafe fn lost(this: LvalueRef<Const<Self>>, mut k: i32) -> i32 {
        unreachable!("Thing::lost is never defined")
    }
}
impl Thing {
    pub unsafe fn make() -> Thing {
        unreachable!("Thing::make is never defined")
    }
}
impl Thing {
    pub unsafe fn operator_call(this: LvalueRef<Self>, mut _a0: i32) {
        unreachable!("Thing::operator() is never defined")
    }
}
pub static mut absent_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { unsafe { <i32>::zero_init() } });

pub static mut full_7: std::cell::LazyCell<Full> =
    std::cell::LazyCell::new(|| unsafe { unsafe { <Full>::zero_init() } });

pub static mut fulls_8: std::cell::LazyCell<[Full; 2]> =
    std::cell::LazyCell::new(|| unsafe { unsafe { <[Full; 2]>::zero_init() } });

pub unsafe fn missing_4(mut a: i32, mut b: *const libc::c_char) -> i32 {
    unreachable!("missing is never defined")
}
pub static mut names_1: std::cell::LazyCell<[*const libc::c_char; 3]> =
    std::cell::LazyCell::new(|| unsafe { unsafe { <[*const libc::c_char; 3]>::zero_init() } });

pub unsafe fn never_5(mut t: i32) -> i32 {
    unreachable!("never is never defined")
}
pub unsafe fn release_3(mut o: *mut Opaque) {
    unreachable!("release is never defined")
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct Opaque;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const fn_11);
}
