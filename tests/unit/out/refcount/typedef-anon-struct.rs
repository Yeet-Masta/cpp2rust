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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Outer_RunInfo {
    #[offset(0)]
    pub block_idx: i32,
    #[offset(4)]
    pub num_extra_zero_runs: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub runs: CxxVector<Outer_RunInfo>,
}
impl Outer {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Outer>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, runs),
            ((field_ptr!(_a0, runs)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, runs), ());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(o, Outer::constructor_1());
    let mut info: Outer_RunInfo = <Outer_RunInfo>::default();
    info.block_idx = 1;
    info.num_extra_zero_runs = 2;
    CxxVector::push_back((field_ptr!(o.as_pointer(), runs)).bind_lvalue(), info);
    assert!({ ((*o.borrow()).runs).size() == 1_usize });
    assert!(field!({ ((*o.borrow()).runs).element(0_usize) }, block_idx).read() == 1);
    assert!(
        field!(
            { ((*o.borrow()).runs).element(0_usize) },
            num_extra_zero_runs
        )
        .read()
            == 2
    );
    return 0;
}
pub fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<Outer_RunInfo>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Outer_RunInfo> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Outer_RunInfo> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_1(_a0: LvalueRef<Const<CxxAllocator<Outer_RunInfo>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_construct_2(
    _a0: LvalueRef<CxxAllocator<Outer_RunInfo>>,
    mut object: Ptr<Outer_RunInfo>,
    args: LvalueRef<Const<Outer_RunInfo>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Outer_RunInfo>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_3(
    _a0: LvalueRef<CxxAllocator<Outer_RunInfo>>,
    mut object: Ptr<Outer_RunInfo>,
    args: RvalueRef<Outer_RunInfo>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Outer_RunInfo>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_destroy_4(
    _a0: LvalueRef<CxxAllocator<Outer_RunInfo>>,
    mut object: Ptr<Outer_RunInfo>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_operator_EqualEqual_5(
    _a0: LvalueRef<Const<CxxAllocator<Outer_RunInfo>>>,
    _a1: LvalueRef<Const<CxxAllocator<Outer_RunInfo>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Outer_RunInfo {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Outer_RunInfo {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
