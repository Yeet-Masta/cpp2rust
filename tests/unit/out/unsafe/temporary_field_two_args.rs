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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Inner {
    pub values: CxxVector<i32>,
}
impl Inner {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Inner>) {
        let _a0 = _a0.as_ptr() as *mut Inner;
        Constructor::construct(
            &raw mut (*this).values,
            ((&mut (*_a0).values).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).values, ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Outer {
    pub values: CxxVector<i32>,
    pub inner: Inner,
}
impl Outer {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Outer>) {
        let _a0 = _a0.as_ptr() as *mut Outer;
        Constructor::construct(
            &raw mut (*this).values,
            ((&mut (*_a0).values).bind_rvalue(),),
        );
        Inner::constructor_3(&raw mut (*this).inner, RvalueRef::bind(&mut (*_a0).inner));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).values, ());
        Inner::constructor_1(&raw mut (*this).inner);
    }
}
pub unsafe fn make_0(__return: *mut Outer) {
    {
        Constructor::construct(
            &raw mut (*__return).values,
            (
                (&mut (CxxInitializerList::new(&mut ([1, 2, 3]) as *const i32, 3)))
                    .bind_parameter_object(),
            ),
        );
        {
            Constructor::construct(
                &raw mut (*&raw mut (*__return).inner).values,
                (
                    (&mut (CxxInitializerList::new(&mut ([4, 5, 6]) as *const i32, 3)))
                        .bind_parameter_object(),
                ),
            );
        };
    };
    return;
}
pub unsafe fn two_1(
    a: LvalueRef<Const<CxxVector<i32>>>,
    b: LvalueRef<Const<CxxVector<i32>>>,
) -> i32 {
    let a = a.as_ptr() as *const CxxVector<i32>;
    let b = b.as_ptr() as *const CxxVector<i32>;
    return (*(*a).element(0_usize)) + (*(*b).element(2_usize));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_0: Outer = ZeroInitialization::zero_init());
        temporary!(__tmp_1: Outer = ZeroInitialization::zero_init());
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
            let _a: *const CxxVector<i32> =
                &(*(temporary!(__tmp_0, make_0(&raw mut __tmp_0,)))).values;
            let _b: *const CxxVector<i32> = &(*(temporary!(__tmp_1, make_0(&raw mut __tmp_1,))))
                .inner
                .values;
            two_1(LvalueRef::bind(_a), LvalueRef::bind(_b))
        })
    };
    return 0;
}
pub unsafe fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_4(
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
pub unsafe fn allocator_construct_5(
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
pub unsafe fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_operator_EqualEqual_7(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn __cpp2rust_init_globals() {}
