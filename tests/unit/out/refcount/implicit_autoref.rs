extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl Holder {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(field_ptr!(this, v), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, v), ());
    }
}
pub fn write_through_0(mut p: Ptr<i32>) {
    p.write(42);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| CxxVector::construct(v.clone(), ()));
    CxxVector::push_back((v.as_pointer()).bind_lvalue(), 10);
    CxxVector::push_back((v.as_pointer()).bind_lvalue(), 20);
    let mut p: Ptr<CxxVector<i32>> = v.as_pointer();
    let mut a: i32 = ({ (*p.upgrade().deref()).element(0_usize) }).read();
    ({ (*p.upgrade().deref()).element(1_usize) }).write(30);
    object!(h, Holder::constructor_1());
    CxxVector::push_back((field_ptr!(h.as_pointer(), v)).bind_lvalue(), 40);
    CxxVector::push_back((field_ptr!(h.as_pointer(), v)).bind_lvalue(), 50);
    let mut hp: Ptr<Holder> = h.as_pointer();
    let mut b: i32 = ({ ((*hp.upgrade().deref()).v).element(0_usize) }).read();
    ({ ((*hp.upgrade().deref()).v).element(1_usize) }).write(60);
    assert!(a == 10);
    assert!((({ (*p.upgrade().deref()).element(1_usize) }).read()) == 30);
    assert!(b == 40);
    assert!((({ ((*hp.upgrade().deref()).v).element(1_usize) }).read()) == 60);
    {
        write_through_0({ (*p.upgrade().deref()).at(0_usize) })
    };
    assert!((({ (*p.upgrade().deref()).element(0_usize) }).read()) == 42);
    return 0;
}
pub fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_3(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_5(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_operator_EqualEqual_6(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn __cpp2rust_init_globals() {}
