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
pub struct Foo {
    pub v: i32,
    pub w: i32,
}
impl Foo {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Foo {
    fn default() -> Self {
        unsafe { Foo { v: 0_i32, w: 7 } }
    }
}
pub unsafe fn test_0() {
    object!(v, CxxVector<Foo>, |v| Constructor::construct(v, (2_usize,)));
    assert!((((*(v).element(0_usize)).v) == (0)) && (((*(v).element(0_usize)).w) == (7)));
    assert!((((*(v).element(1_usize)).v) == (0)) && (((*(v).element(1_usize)).w) == (7)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    return 0;
}
pub unsafe fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<Foo>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Foo {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Foo>;
    return <CxxAllocator<Foo> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<Foo>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Foo>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Foo>() as u64) as usize;
}
pub unsafe fn allocator_construct_3(_a0: LvalueRef<CxxAllocator<Foo>>, mut object: *mut Foo) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Foo>;
    {
        let __p: *mut Foo = (object as *mut ::libc::c_void).cast();
        (__p).write(<Foo>::default());
        __p
    };
}
pub unsafe fn allocator_destroy_4(_a0: LvalueRef<CxxAllocator<Foo>>, mut object: *mut Foo) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Foo>;
}
impl Constructor<()> for Foo {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
