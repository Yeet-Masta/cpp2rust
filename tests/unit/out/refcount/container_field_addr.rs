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
#[byte_size(32)]
pub struct S {
    #[offset(0)]
    pub tag: i32,
    #[offset(8)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl S {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<S>) {
        let _a0 = _a0.as_pointer();
        field!(this, tag).write({ (*_a0.upgrade().deref()).tag });
        CxxVector::construct(field_ptr!(this, v), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, tag).write(0_i32);
        CxxVector::construct(field_ptr!(this, v), ());
    }
}
pub fn add_0(mut v: Ptr<CxxVector<i32>>, mut k: i32) {
    CxxVector::push_back(((v).clone()).bind_lvalue(), k);
}
pub fn run_1(mut h: Ptr<S>) {
    {
        add_0(field_ptr!(h, v), field!(h, tag).read())
    };
    let mut pv: Ptr<CxxVector<i32>> = field_ptr!(h, v);
    CxxVector::push_back(((pv).clone()).bind_lvalue(), {
        ((*pv.upgrade().deref()).size()) as i32
    });
    assert!({
        (((*h.upgrade().deref()).v).size() == 2_usize)
            && ((({ ((*h.upgrade().deref()).v).element(0_usize) }).read()) == 7)
            && ((({ ((*h.upgrade().deref()).v).element(1_usize) }).read()) == 1)
    });
    assert!(field!(h, tag).read() == 7);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(local, S::constructor_1());
    (*local.borrow_mut()).tag = 7;
    {
        run_1(local.as_pointer())
    };
    let mut heap: Ptr<S> = {
        let __p = Ptr::alloc(<S as ZeroInitialization>::zero_init());
        S::constructor_1(__p.clone());
        __p
    };
    field!(heap, tag).write(7);
    {
        run_1((heap).clone())
    };
    {
        let __p = (heap).clone();
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    return 0;
}
pub fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_4(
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
pub fn allocator_construct_5(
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
pub fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_operator_EqualEqual_7(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn __cpp2rust_init_globals() {}
