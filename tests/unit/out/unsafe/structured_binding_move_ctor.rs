#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<Movable_>) {
        let other = other.as_ptr() as *mut Movable_;
        (&raw mut (*this).x).write((*other).x);
        (&raw mut (*this).y).write((*other).y);
        (*other).x = 0;
        (*other).y = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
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
    object!(__decomp_2, Movable_::constructor_3(RvalueRef::bind(&mut m)));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (1));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (0));
    assert!((__decomp_2.x) == (3));
    assert!((__decomp_2.y) == (4));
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
    object!(__decomp_3, Holder, |__decomp_3| Holder::extract(
        RvalueRef::bind(&raw mut h),
        __decomp_3,
    ));
    assert!(((__decomp_3.xs).size()) == (3_usize));
    assert!(((__decomp_3.ys).size()) == (2_usize));
    assert!((*(__decomp_3.xs).element(2_usize)) == (3));
    assert!((*(__decomp_3.ys).element(0_usize)) == (4));
    assert!((h.xs).empty());
    assert!((h.ys).empty());
    return 0;
}
pub unsafe fn allocator_allocate_4(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_5(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_6(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_7(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_8(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_operator_EqualEqual_9(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
}
