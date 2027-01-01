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
pub struct U16 {
    pub v: [u8; 2],
}
impl U16 {
    pub unsafe fn to_u32(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const U16;
        return ((((*this).v[(0) as usize] as i32) << (8)) | ((*this).v[(1) as usize] as i32))
            as u32;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Rec {
    pub sel: U16,
    pub off: U16,
}
impl Rec {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Rec>>) {
        let o = o.as_ptr() as *const Rec;
        (&raw mut (*this).sel).write(<U16>::default());
        (&raw mut (*this).off).write(<U16>::default());
        Rec::copy_assign(LvalueRef::bind(&raw mut (*this)), LvalueRef::bind(o));
    }
    pub unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Rec>>) {
        let this = this.as_ptr() as *mut Rec;
        let o = o.as_ptr() as *const Rec;
        (*this).sel = (*o).sel;
        (*this).off = (*o).off;
    }
}
impl CopyAssignable for Rec {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        Rec::copy_assign(this, LvalueRef::bind(src.as_ptr() as *const Rec));
        this
    }
}
impl MoveAssignable for Rec {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        Rec::copy_assign(this, LvalueRef::bind(src.as_ptr() as *mut Rec));
        this
    }
}
impl Default for Rec {
    fn default() -> Self {
        unsafe {
            Rec {
                sel: <U16>::default(),
                off: <U16>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct F4 {
    pub format: U16,
    pub length: U16,
    pub x: [U16; 2],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct F14 {
    pub format: U16,
    pub count: U16,
    pub recs: [Rec; 1],
}
impl F14 {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<F14>>) {
        let _a0 = _a0.as_ptr() as *const F14;
        (&raw mut (*this).format).write((*_a0).format);
        (&raw mut (*this).count).write((*_a0).count);
        for __tmp_0 in 0..1 {
            Rec::constructor_2(
                &raw mut (*&raw mut (*this).recs)[__tmp_0],
                LvalueRef::bind((*_a0).recs.as_ptr().offset((__tmp_0) as isize) as *const Rec),
            );
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<F14>) {
        let _a0 = _a0.as_ptr() as *mut F14;
        (&raw mut (*this).format).write((*_a0).format);
        (&raw mut (*this).count).write((*_a0).count);
        for __tmp_1 in 0..1 {
            Rec::constructor_2(
                &raw mut (*&raw mut (*this).recs)[__tmp_1],
                LvalueRef::bind(&(*_a0).recs[__tmp_1]),
            );
        }
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for F14 {
    fn default() -> Self {
        unsafe {
            F14 {
                format: <U16>::default(),
                count: <U16>::default(),
                recs: std::array::from_fn::<_, 1, _>(|_| <Rec>::default()),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub union anon_0 {
    pub format: U16,
    pub f4: F4,
    pub f14: ::std::mem::ManuallyDrop<F14>,
}
impl Default for anon_0 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct Sub {
    pub u: anon_0,
}
pub static mut data_1: std::cell::LazyCell<[libc::c_char; 19]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(*b"\0\x01\0\x04\0\x08\x01\x02\0\x03\0\x0e\0\x01\0\x07\0\t\0")
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: *const Sub = (*std::cell::LazyCell::force_mut(&mut *&raw mut data_1))
        .as_ptr()
        .offset((2) as isize) as *const Sub;
    libc::printf(
        c"%u %u %u %u\n".as_ptr() as *const libc::c_char,
        U16::to_u32(LvalueRef::bind(&raw const (*s).u.format)),
        U16::to_u32(LvalueRef::bind(&raw const (*s).u.f4.length)),
        U16::to_u32(LvalueRef::bind(&raw const (*s).u.f4.x[(0) as usize])),
        U16::to_u32(LvalueRef::bind(&raw const (*s).u.f4.x[(1) as usize])),
    );
    let mut t: *const Sub = (*std::cell::LazyCell::force_mut(&mut *&raw mut data_1))
        .as_ptr()
        .offset((10) as isize) as *const Sub;
    if (U16::to_u32(LvalueRef::bind(&raw const (*t).u.format))) == (14_u32) {
        let mut f: *const F14 = &(*(&raw const (*t).u.f14).cast_mut().cast::<F14>()) as *const F14;
        libc::printf(
            c"%u %u %u\n".as_ptr() as *const libc::c_char,
            U16::to_u32(LvalueRef::bind(&raw const (*f).count)),
            U16::to_u32(LvalueRef::bind(
                &raw const (*(*f).recs.as_ptr().add((0) as usize)).sel,
            )),
            U16::to_u32(LvalueRef::bind(
                &raw const (*(*f).recs.as_ptr().add((0) as usize)).off,
            )),
        );
    }
    object!(
        r,
        Rec::constructor_2(LvalueRef::bind(
            &(*(*(&raw const (*t).u.f14).cast_mut().cast::<F14>())
                .recs
                .as_ptr()
                .add((0) as usize))
        ))
    );
    libc::printf(
        c"%u\n".as_ptr() as *const libc::c_char,
        U16::to_u32(LvalueRef::bind(&raw const r.off)),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const data_1);
}
