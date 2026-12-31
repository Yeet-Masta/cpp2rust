#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
impl Handle_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<Handle_>>,
        mut next: *mut One,
    ) {
        let other = (other.as_ptr() as *const Handle_);
        (&raw mut (*this).p).write((*other).p.offset(((*next).value) as isize));
        {
            let __p = next;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Handle_ {
    pub unsafe fn constructor_3_2(
        this: *mut Self,
        other: LvalueRef<Const<Handle_>>,
        mut next: *mut Two,
    ) {
        let other = (other.as_ptr() as *const Handle_);
        (&raw mut (*this).p).write((*other).p.offset(((*next).value) as isize));
        {
            let __p = next;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Handle_ {
    pub p: *mut i32,
}
impl Handle_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<Handle_>>) {
        let other = (other.as_ptr() as *const Handle_);
        (&raw mut (*this).p).write((*other).p);
    }
    pub unsafe fn get_7_struct_One(this: LvalueRef<Const<Self>>, mut next: *mut One) -> i32 {
        let this = (this.as_ptr() as *const Handle_);
        return ((((((*this).p as usize)
            .wrapping_sub(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut cells_0)).as_mut_ptr() as usize,
            )
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64) as i32)
            + ((*next).value));
    }
    pub unsafe fn get_7_struct_Two(this: LvalueRef<Const<Self>>, mut next: *mut Two) -> i32 {
        let this = (this.as_ptr() as *const Handle_);
        return ((((((*this).p as usize)
            .wrapping_sub(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut cells_0)).as_mut_ptr() as usize,
            )
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64) as i32)
            + ((*next).value));
    }
}
impl CopyAssignable for Handle_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        Handle_::copy_assign(this, LvalueRef::bind((src.as_ptr() as *const Handle_)));
        this
    }
}
impl MoveAssignable for Handle_ {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        Handle_::copy_assign(this, LvalueRef::bind((src.as_ptr() as *mut Handle_)));
        this
    }
}
impl Default for Handle_ {
    fn default() -> Self {
        unsafe {
            Handle_ {
                p: (*std::cell::LazyCell::force_mut(&mut *&raw mut cells_0)).as_mut_ptr(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct One {
    pub value: i32,
}
impl One {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for One {
    fn default() -> Self {
        unsafe { One { value: 1 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Two {
    pub value: i32,
}
impl Two {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Two {
    fn default() -> Self {
        unsafe { Two { value: 2 } }
    }
}
pub static mut cells_0: std::cell::LazyCell<[i32; 8]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 8] });
impl Handle_ {}
impl Handle_ {}
impl Handle_ {
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<Handle_>>,
    ) -> LvalueRef<Const<Handle_>> {
        let this = (this.as_ptr() as *mut Handle_);
        let other = (other.as_ptr() as *const Handle_);
        (*this).p = (*other).p;
        return LvalueRef::bind(&(*this));
    }
}
impl Handle_ {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<Handle_>>,
    ) -> bool {
        let this = (this.as_ptr() as *const Handle_);
        let other = (other.as_ptr() as *const Handle_);
        return (((*this).p) == ((*other).p));
    }
}
impl Handle_ {
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<Handle_>>,
    ) -> bool {
        let this = (this.as_ptr() as *const Handle_);
        let other = (other.as_ptr() as *const Handle_);
        return (((*this).p) < ((*other).p));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: Handle_ = <Handle_>::default();
    object!(
        b,
        Handle_::constructor_3_1(
            LvalueRef::bind(&a),
            (Box::leak(Box::<One>::new(<One>::default())) as *mut One)
        )
    );
    object!(
        c,
        Handle_::constructor_3_2(
            LvalueRef::bind(&b),
            (Box::leak(Box::<Two>::new(<Two>::default())) as *mut Two)
        )
    );
    let mut one: One = <One>::default();
    let mut two: Two = <Two>::default();
    assert!(
        ((Handle_::get_7_struct_One(LvalueRef::bind(&raw const c), (&mut one as *mut One),))
            == (4))
    );
    assert!(
        ((Handle_::get_7_struct_Two(LvalueRef::bind(&raw const c), (&mut two as *mut Two),))
            == (5))
    );
    assert!(
        ((Handle_::operator_lt(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),))
            && (!(Handle_::operator_lt(LvalueRef::bind(&raw const c), LvalueRef::bind(&b),)))
            && (!(Handle_::operator_eq(LvalueRef::bind(&raw const a), LvalueRef::bind(&b),))))
    );
    let assigned: *const Handle_ =
        &(*((Handle_::copy_assign(LvalueRef::bind(&raw mut a), LvalueRef::bind(&c))).as_ptr()
            as *const Handle_));
    assert!(
        ((Handle_::operator_eq(LvalueRef::bind(&raw const a), LvalueRef::bind(&c),))
            && ((assigned) == ((&mut a as *mut Handle_).cast_const())))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const cells_0);
}
