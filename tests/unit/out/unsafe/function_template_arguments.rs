#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn over_0(mut x: i32) {
    libc::printf(c"int %d\n".as_ptr() as *const libc::c_char, x);
}
pub unsafe fn over_1(mut x: f64) {
    libc::printf(c"double %g\n".as_ptr() as *const libc::c_char, x);
}
pub unsafe fn call_2() {
    (over_0)(3);
    (Some(over_0 as unsafe fn(i32))).unwrap()(4);
    (over_0)(5);
}
pub unsafe fn call_ref_3() {
    (Some(over_1 as unsafe fn(f64))).unwrap()(1.5_f64);
}
pub unsafe fn twice_4(mut x: i32) -> i32 {
    return (2) * (x);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Converts {
    pub f: Option<unsafe fn(i32) -> i32>,
}
impl Converts {
    pub unsafe fn to_Optionunsafefni32_i32(
        this: LvalueRef<Const<Self>>,
    ) -> Option<unsafe fn(i32) -> i32> {
        let this = this.as_ptr() as *const Converts;
        return (*this).f;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct ConvertsRef {
    __empty: EmptyObject,
}
impl ConvertsRef {
    pub unsafe fn to_Optionunsafefni32_i32(
        this: LvalueRef<Const<Self>>,
    ) -> Option<unsafe fn(i32) -> i32> {
        let this = this.as_ptr() as *const ConvertsRef;
        return Some(twice_4 as unsafe fn(i32) -> i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct ConvertsConst {
    pub f: Option<unsafe fn(i32) -> i32>,
}
impl ConvertsConst {
    pub unsafe fn to_pconstOptionunsafefni32_i32(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Option<unsafe fn(i32) -> i32>>> {
        let this = this.as_ptr() as *const ConvertsConst;
        return LvalueRef::bind(&((*this).f));
    }
}
pub unsafe fn name_5() -> *const libc::c_char {
    return c"other".as_ptr();
}
pub unsafe fn name_6() -> *const libc::c_char {
    return c"char".as_ptr();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Friendly_int_ {
    secret: i32,
}
impl Friendly_int_ {
    pub unsafe fn get(this: LvalueRef<Self>) -> *const libc::c_char {
        let this = this.as_ptr() as *mut Friendly_int_;
        return name_6();
    }
    pub unsafe fn get_int(this: LvalueRef<Self>) -> *const libc::c_char {
        let this = this.as_ptr() as *mut Friendly_int_;
        return name_5();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Friendly_int_ {
    fn default() -> Self {
        unsafe { Friendly_int_ { secret: 9 } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    call_2();
    call_2();
    call_ref_3();
    let mut c: Converts = Converts {
        f: Some(twice_4 as unsafe fn(i32) -> i32),
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (Converts::to_Optionunsafefni32_i32(LvalueRef::bind(&raw const c))).unwrap()(4),
    );
    {
        temporary!(__tmp_0: ConvertsRef = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (ConvertsRef::to_Optionunsafefni32_i32(LvalueRef::bind(
                &(*(temporary!(__tmp_0 = <ConvertsRef>::default()))),
            )))
            .unwrap()(5),
        )
    };
    let mut k: ConvertsConst = ConvertsConst {
        f: Some(twice_4 as unsafe fn(i32) -> i32),
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((ConvertsConst::to_pconstOptionunsafefni32_i32(LvalueRef::bind(&raw const k))).as_ptr()
            as *const Option<unsafe fn(i32) -> i32>))
            .unwrap()(6),
    );
    let mut lambda: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
        unsafe {
            return (x) + (1);
        }
    });
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (Some(|mut x: i32| -> i32 {
            unsafe {
                return (x) + (1);
            }
        }))
        .unwrap()(1),
    );
    let mut f: Friendly_int_ = <Friendly_int_>::default();
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        Friendly_int_::get(LvalueRef::bind(&raw mut f)),
        Friendly_int_::get_int(LvalueRef::bind(&raw mut f)),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
