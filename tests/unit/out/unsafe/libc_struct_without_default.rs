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
pub struct UserDefined {
    pub a: [i32; 1],
    pub v: CxxVector<i32>,
}
impl UserDefined {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<UserDefined>) {
        let _a0 = _a0.as_ptr() as *mut UserDefined;
        for __i in 0..1 {
            Constructor::construct(
                &raw mut (*(&raw mut (*this).a))[__i],
                ((&raw mut ((&mut (*_a0)).a)[__i]).bind_rvalue(),),
            );
        }
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).a).write(std::array::from_fn::<_, 1, _>(|_| 0_i32));
        Constructor::construct(&raw mut (*this).v, ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct FieldIsLibcType {
    pub addr: libc::sockaddr,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: ::libc::pollfd = std::mem::zeroed();
    p.fd = -1_i32;
    p.events = 0_i16;
    p.revents = 2_i16;
    assert!((p.fd) == (-1_i32));
    assert!((p.events as i32) == (0));
    assert!((p.revents as i32) == (2));
    let mut ia: ::libc::in_addr = std::mem::zeroed();
    ia.s_addr = 1 as ::libc::in_addr_t;
    assert!((ia.s_addr) == (1 as ::libc::in_addr_t));
    let mut t: ::libc::tm = std::mem::zeroed();
    t.tm_year = 124;
    t.tm_mon = 5;
    t.tm_mday = 15;
    assert!((t.tm_year) == (124));
    assert!((t.tm_mon) == (5));
    assert!((t.tm_mday) == (15));
    let mut st: ::libc::stat = std::mem::zeroed();
    st.st_size = 1024 as ::libc::off_t;
    assert!((st.st_size) == (1024 as ::libc::off_t));
    object!(ud, UserDefined::constructor_1());
    ud.a[0_usize] = 3;
    assert!((ud.a[0_usize]) == (3));
    assert!(((ud.v).size()) == (0_usize));
    let mut filt: FieldIsLibcType = <FieldIsLibcType>::default();
    filt.addr.sa_family = 2 as libc::sa_family_t;
    assert!((filt.addr.sa_family as i32) == (2));
    return 0;
}
pub unsafe fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_1(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_2(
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
pub unsafe fn allocator_construct_3(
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
pub unsafe fn allocator_destroy_4(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_operator_EqualEqual_5(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn __cpp2rust_init_globals() {}
