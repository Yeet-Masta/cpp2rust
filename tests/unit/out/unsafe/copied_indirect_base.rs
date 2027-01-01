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
pub struct Off {
    pub v: u32,
    pub w: [u8; 2],
}
impl Off {
    pub unsafe fn operator_assign_1(this: LvalueRef<Self>, mut x: u32) -> LvalueRef<Off> {
        let this = this.as_ptr() as *mut Off;
        (*this).v = x;
        (*this).w[(1) as usize] = x as u8;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn to_u32(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const Off;
        return ((*this).v).wrapping_add((*this).w[(1) as usize] as u32);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Off {
    fn default() -> Self {
        unsafe {
            Off {
                v: 0_u32,
                w: [1_u8, 2_u8],
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Num {
    pub __base: Off,
}
impl Num {
    pub unsafe fn twice(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const Num;
        return (2_u32).wrapping_mul((*this).__base.v);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Num {
    fn default() -> Self {
        unsafe {
            Num {
                __base: <Off>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct To_int_ {
    pub __base: Num,
}
impl To_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_assign_4(this: LvalueRef<Self>, mut x: u32) -> LvalueRef<To_int_> {
        let this = this.as_ptr() as *mut To_int_;
        (*this).__base.__base.v = x;
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for To_int_ {
    fn default() -> Self {
        unsafe {
            To_int_ {
                __base: <Num>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct To_char_ {
    pub __base: Num,
}
impl To_char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_assign_4(this: LvalueRef<Self>, mut x: u32) -> LvalueRef<To_char_> {
        let this = this.as_ptr() as *mut To_char_;
        (*this).__base.__base.v = x;
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for To_char_ {
    fn default() -> Self {
        unsafe {
            To_char_ {
                __base: <Num>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Rec {
    pub tag: i32,
    pub a: To_int_,
    pub b: To_char_,
}
impl Rec {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Rec>>) {
        let o = o.as_ptr() as *const Rec;
        (&raw mut (*this).tag).write(3);
        (&raw mut (*this).a).write(<To_int_>::default());
        (&raw mut (*this).b).write(<To_char_>::default());
        Rec::copy_assign(LvalueRef::bind(&raw mut (*this)), LvalueRef::bind(o));
    }
    pub unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Rec>>) {
        let this = this.as_ptr() as *mut Rec;
        let o = o.as_ptr() as *const Rec;
        (*this).tag = (*o).tag;
        let mut x: Off = (*o).a.__base.__base;
        To_int_::operator_assign_4(
            LvalueRef::bind(&raw mut (*this).a),
            Off::to_u32(LvalueRef::bind(&raw const x)),
        );
        x = (*o).b.__base.__base;
        To_char_::operator_assign_4(
            LvalueRef::bind(&raw mut (*this).b),
            Off::to_u32(LvalueRef::bind(&raw const x)),
        );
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
                tag: 3,
                a: <To_int_>::default(),
                b: <To_char_>::default(),
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut r: Rec = <Rec>::default();
    To_int_::operator_assign_4(LvalueRef::bind(&raw mut r.a), 5_u32);
    To_char_::operator_assign_4(LvalueRef::bind(&raw mut r.b), 6_u32);
    object!(s, Rec::constructor_2(LvalueRef::bind(&r)));
    libc::printf(
        c"%u %u\n".as_ptr() as *const libc::c_char,
        s.a.__base.__base.v,
        Num::twice(LvalueRef::bind(&raw const s.b.__base)),
    );
    let mut t: To_int_ = <To_int_>::default();
    To_int_::operator_assign_4(LvalueRef::bind(&raw mut t), 7_u32);
    let mut o: Off = t.__base.__base;
    o = t.__base.__base;
    let mut p: *const Rec = (&raw mut s as *mut Rec).cast_const();
    let mut q: Off = (*p).b.__base.__base;
    let mut list: [Off; 2] = [t.__base.__base, (*p).a.__base.__base];
    libc::printf(
        c"%u %u %u %u\n".as_ptr() as *const libc::c_char,
        o.v,
        q.v,
        list[(0) as usize].v,
        list[(1) as usize].v,
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
