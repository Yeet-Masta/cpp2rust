extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut vec_, CxxVector<u32>, |vec_| CxxVector::construct(
        vec_,
        ()
    ));
    CxxVector::push_back(&mut vec_, 67305985_u32);
    CxxVector::push_back(&mut vec_, 134678021_u32);
    let mut bytes: Ptr<u8> = (vec_).data().reinterpret_cast::<u8>();
    assert!(((elem!(bytes, 0).read()) as i32) == 1);
    assert!(((elem!(bytes, 1).read()) as i32) == 2);
    assert!(((elem!(bytes, 2).read()) as i32) == 3);
    assert!(((elem!(bytes, 3).read()) as i32) == 4);
    assert!(((elem!(bytes, 4).read()) as i32) == 5);
    assert!(((elem!(bytes, 7).read()) as i32) == 8);
    elem!(bytes, 4).write(255_u8);
    assert!(((vec_).element(1_usize).read()) == 134678271_u32);
    return 0;
}
pub fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<u32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<u32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<u32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_1(_a0: LvalueRef<Const<CxxAllocator<u32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u32>() as u64) as usize;
}
pub fn allocator_construct_2(
    _a0: LvalueRef<CxxAllocator<u32>>,
    mut object: Ptr<u32>,
    args: RvalueRef<u32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_3(_a0: LvalueRef<CxxAllocator<u32>>, mut object: Ptr<u32>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {}
