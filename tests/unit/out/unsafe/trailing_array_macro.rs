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
pub struct U16 {
    pub v: [u8; 2],
}
impl U16 {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn to_u32(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const U16;
        return ((((*this).v[(0) as usize] as i32) * (256)) + ((*this).v[(1) as usize] as i32))
            as u32;
    }
    pub unsafe fn twice(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const U16;
        return (2_u32).wrapping_mul(U16::to_u32(LvalueRef::bind(&raw const (*this))));
    }
    pub unsafe fn operator_assign_4(this: LvalueRef<Self>, mut i: u32) -> LvalueRef<U16> {
        let this = this.as_ptr() as *mut U16;
        (*this).v[(0) as usize] = ((i) >> (8)) as u8;
        (*this).v[(1) as usize] = i as u8;
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for U16 {
    fn default() -> Self {
        unsafe { U16 { v: [0_u8; 2] } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Unsized_U16_ {
    pub arrayZ: [U16; 1],
}
impl Unsized_U16_ {
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: u32,
    ) -> LvalueRef<Const<U16>> {
        let this = this.as_ptr() as *const Unsized_U16_;
        return LvalueRef::bind((*this).arrayZ.as_ptr().add((i) as usize));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Unsized_U16_ {
    fn default() -> Self {
        unsafe {
            Unsized_U16_ {
                arrayZ: [<U16>::default(); 1],
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Arr_U16__U16_ {
    pub len: U16,
    pub arrayZ: [U16; 1],
}
impl Arr_U16__U16_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Arr_U16__U16_ {
    fn default() -> Self {
        unsafe {
            Arr_U16__U16_ {
                len: <U16>::default(),
                arrayZ: [<U16>::default(); 1],
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Arr_int__int_ {
    pub len: i32,
    pub arrayZ: [i32; 1],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Rule {
    pub count: U16,
    pub input: Unsized_U16_,
}
impl Rule {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Rule {
    fn default() -> Self {
        unsafe {
            Rule {
                count: <U16>::default(),
                input: <Unsized_U16_>::default(),
            }
        }
    }
}
pub unsafe fn match_0(r: LvalueRef<Const<Rule>>, mut f: FnPtr<fn(u32) -> bool>) -> bool {
    let r = r.as_ptr() as *const Rule;
    let input: *const Unsized_U16_ = &(*r).input;
    return (f.call(U16::to_u32(LvalueRef::bind(
        &raw const (*(*input).arrayZ.as_ptr().add((0) as usize)),
    )))) && (((U16::to_u32(LvalueRef::bind(&raw const (*r).count))) <= (1_u32))
        || (f.call(U16::to_u32(LvalueRef::bind(
            &raw const (*(*input).arrayZ.as_ptr().add((1) as usize)),
        )))))
        && ((U16::twice(LvalueRef::bind(
            &raw const (*(*input).arrayZ.as_ptr().add((2) as usize)),
        ))) == (18_u32));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut m: *mut ::libc::c_void = c_malloc(64_usize);
    let mut r: *mut Rule = {
        let __p: *mut Rule = (m).cast();
        (__p).write(<Rule>::default());
        __p
    };
    U16::operator_assign_4(LvalueRef::bind(&raw mut (*r).count), 3_u32);
    let mut p: *mut U16 = (*r).input.arrayZ.as_mut_ptr();
    U16::operator_assign_4(LvalueRef::bind(&raw mut (*p.offset((0) as isize))), 7_u32);
    U16::operator_assign_4(LvalueRef::bind(&raw mut (*p.offset((1) as isize))), 8_u32);
    U16::operator_assign_4(LvalueRef::bind(&raw mut (*p.offset((2) as isize))), 9_u32);
    libc::printf(
        c"%d %u %u\n".as_ptr() as *const libc::c_char,
        match_0(
            LvalueRef::bind(&(*r)),
            FnPtr::<fn(u32) -> bool>::new(|mut v: u32| -> bool {
                unsafe {
                    return (v) >= (7_u32);
                }
            }),
        ) as i32,
        U16::to_u32(LvalueRef::bind(
            &raw const (*((Unsized_U16_::operator_index(
                LvalueRef::bind(&raw const (*r).input),
                2_u32,
            ))
            .as_ptr() as *const U16)),
        )),
        U16::to_u32(LvalueRef::bind(
            &raw const (*(*r).input.arrayZ.as_mut_ptr().add((1) as usize)),
        )),
    );
    let mut a: *mut Arr_U16__U16_ = {
        let __p: *mut Arr_U16__U16_ = (m).cast();
        (__p).write(<Arr_U16__U16_>::default());
        __p
    };
    U16::operator_assign_4(LvalueRef::bind(&raw mut (*a).len), 2_u32);
    U16::operator_assign_4(
        LvalueRef::bind(
            &raw mut (*((*a).arrayZ.as_mut_ptr().offset((1) as isize)).offset((0) as isize)),
        ),
        5_u32,
    );
    let ca: *const Arr_U16__U16_ = &(*a);
    libc::printf(
        c"%u %u\n".as_ptr() as *const libc::c_char,
        U16::to_u32(LvalueRef::bind(
            &raw const (*(*ca).arrayZ.as_ptr().add((1) as usize)),
        )),
        U16::twice(LvalueRef::bind(
            &raw const (*(*ca).arrayZ.as_ptr().add((1) as usize)),
        )),
    );
    let mut i: *mut Arr_int__int_ = {
        let __p: *mut Arr_int__int_ = (m).cast();
        (__p).write(<Arr_int__int_>::default());
        __p
    };
    (*(*i).arrayZ.as_mut_ptr().add((1) as usize)) = 4;
    (*(*i).arrayZ.as_mut_ptr().add((2) as usize)) = 6;
    (*(*i).arrayZ.as_mut_ptr().add((1) as usize)) += 2;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(*i).arrayZ.as_mut_ptr().add((1) as usize))
            + (*(*i).arrayZ.as_mut_ptr().add((2) as usize)),
    );
    c_free(m);
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
