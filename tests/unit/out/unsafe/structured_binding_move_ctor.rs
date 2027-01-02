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
pub static mut copies_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Movable_ {
    pub x: i32,
    pub y: i32,
}
impl Movable_ {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<Movable_>>) {
        let other = other.as_ptr() as *const Movable_;
        (&raw mut (*this).x).write((*other).x);
        (&raw mut (*this).y).write((*other).y);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<Movable_>) {
        let other = other.as_ptr() as *mut Movable_;
        (&raw mut (*this).x).write((*other).x);
        (&raw mut (*this).y).write((*other).y);
        (*other).x = 0;
        (*other).y = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Holder {
    pub xs: CxxVector<i32>,
    pub ys: CxxVector<i32>,
}
impl Holder {
    pub unsafe fn extract(this: RvalueRef<Self>, __return: *mut Holder) {
        let this = this.as_ptr() as *mut Holder;
        {
            Constructor::construct(&raw mut (*__return).xs, ((&mut (*this).xs).bind_rvalue(),));
            Constructor::construct(&raw mut (*__return).ys, ((&mut (*this).ys).bind_rvalue(),));
        };
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_ptr() as *mut Holder;
        Constructor::construct(&raw mut (*this).xs, ((&mut (*_a0).xs).bind_rvalue(),));
        Constructor::construct(&raw mut (*this).ys, ((&mut (*_a0).ys).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).xs, ());
        Constructor::construct(&raw mut (*this).ys, ());
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(m, Movable_::constructor_1(3, 4));
    object!(__decomp_3, Movable_::constructor_3(RvalueRef::bind(&mut m)));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_2)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (0));
    assert!((__decomp_3.x) == (3));
    assert!((__decomp_3.y) == (4));
    assert!((m.x) == (0));
    assert!((m.y) == (0));
    object!(h, Holder, |h| {
        Constructor::construct(
            &raw mut (*h).xs,
            (
                (&mut (CxxInitializerList::new(&mut ([1, 2, 3]) as *const i32, 3)))
                    .bind_parameter_object(),
            ),
        );
        Constructor::construct(
            &raw mut (*h).ys,
            (
                (&mut (CxxInitializerList::new(&mut ([4, 5]) as *const i32, 2)))
                    .bind_parameter_object(),
            ),
        );
    });
    object!(__decomp_4, Holder, |__decomp_4| Holder::extract(
        RvalueRef::bind(&raw mut h),
        __decomp_4,
    ));
    assert!(((__decomp_4.xs).size()) == (3_usize));
    assert!(((__decomp_4.ys).size()) == (2_usize));
    assert!((*(__decomp_4.xs).element(2_usize)) == (3));
    assert!((*(__decomp_4.ys).element(0_usize)) == (4));
    assert!((h.xs).empty());
    assert!((h.ys).empty());
    return 0;
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const copies_1);
    std::cell::LazyCell::force(&*&raw const moves_2);
}
