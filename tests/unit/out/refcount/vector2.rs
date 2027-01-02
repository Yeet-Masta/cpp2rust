extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn fn_0(v: LvalueRef<CxxVector<i32>>, v3: ParameterObject<CxxVector<i32>>) {
    let v3 = v3.as_pointer();
    let v = v.as_pointer();
    CxxVector::push_back(((v).clone()).bind_lvalue(), 20);
    let mut x: i32 = 0_i32;
    object!(v2, CxxVector<i32>, |v2| CxxVector::construct(
        v2.clone(),
        ()
    ));
    let mut v4: Ptr<CxxVector<i32>> = (v3).clone();
    CxxVector::push_back((v2.as_pointer()).bind_lvalue(), 0);
    CxxVector::push_back((v2.as_pointer()).bind_lvalue(), 1);
    CxxVector::push_back((v2.as_pointer()).bind_lvalue(), 3);
    x = ({ (*v.upgrade().deref()).element(2_usize) }).read();
    ({ (*v2.borrow()).element(0_usize) }).write(1);
    ({
        (*if true { (v3).clone() } else { (v).clone() }
            .upgrade()
            .deref())
        .element(0_usize)
    })
    .write(7);
    CopyAssignable::copy_assign(
        (v2.as_pointer()).bind_lvalue(),
        ((v).clone()).bind_lvalue_const(),
    )
    .as_pointer();
    ({ (*v4.upgrade().deref()).element(1_usize) }).write(13);
    assert!(x == 6);
    assert!((({ (*v.upgrade().deref()).front() }).read()) == 4);
    assert!((({ (*v.upgrade().deref()).element(1_usize) }).read()) == 5);
    assert!((({ (*v.upgrade().deref()).element(2_usize) }).read()) == 6);
    assert!((({ (*v.upgrade().deref()).back() }).read()) == 20);
    assert!((({ (*v2.borrow()).element(0_usize) }).read()) == 4);
    assert!((({ (*v2.borrow()).element(1_usize) }).read()) == 5);
    assert!((({ (*v2.borrow()).element(2_usize) }).read()) == 6);
    assert!((({ (*v3.upgrade().deref()).element(0_usize) }).read()) == 7);
    assert!((({ (*v3.upgrade().deref()).element(1_usize) }).read()) == 13);
    CxxVector::push_back(((v).clone()).bind_lvalue(), 20);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| CxxVector::construct(v.clone(), ()));
    object!(v2, CxxVector<i32>, |v2| CxxVector::construct(
        v2.clone(),
        ()
    ));
    CxxVector::push_back((v.as_pointer()).bind_lvalue(), 4);
    CxxVector::push_back((v.as_pointer()).bind_lvalue(), 5);
    CxxVector::push_back((v.as_pointer()).bind_lvalue(), 6);
    CxxVector::push_back((v2.as_pointer()).bind_lvalue(), 8);
    CxxVector::push_back((v2.as_pointer()).bind_lvalue(), 9);
    {
        temporary!(__tmp_0: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_0,
                CxxVector::construct(
                    __tmp_0.as_pointer(),
                    ((v2.as_pointer()).bind_lvalue_const(),)
                )
            );
            fn_0(
                LvalueRef::bind(v.as_pointer()),
                ParameterObject::bind(__tmp_0.as_pointer()),
            )
        }
    };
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
