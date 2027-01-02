extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    object!(src, CxxVector<i32>, |src| CxxVector::construct(
        src.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*src.borrow()).begin()));
    object!(mut dst, CxxVector<i32>, |dst| CxxVector::construct(
        dst,
        ((src.as_pointer()).bind_rvalue(),)
    ));
    assert!(
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            == ((dst).element(0_usize))
    );
    assert!(
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .read())
            == 1
    );
}
pub fn test_1() {
    object!(src, CxxVector<i32>, |src| CxxVector::construct(
        src.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(dst, CxxVector<i32>, |dst| CxxVector::construct(
        dst.clone(),
        ()
    ));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*src.borrow()).begin()));
    MoveAssignable::move_assign(
        (dst.as_pointer()).bind_lvalue(),
        (src.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
    assert!(
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            == ({ (*dst.borrow()).element(0_usize) })
    );
    PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    assert!(
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .read())
            == 2
    );
}
pub fn test_2() {
    object!(a, CxxVector<i32>, |a| CxxVector::construct(
        a.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, CxxVector<i32>, |b| CxxVector::construct(
        b.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([3,])))).decay(),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let it_a: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*a.borrow()).begin()));
    let it_b: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*b.borrow()).begin()));
    Swappable::swap(
        (a.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_lvalue(),
    );
    assert!(
        ((Indirection::indirection((it_a.as_pointer()).bind_lvalue_const())).as_pointer())
            == ({ (*b.borrow()).element(0_usize) })
    );
    assert!(
        ((Indirection::indirection((it_b.as_pointer()).bind_lvalue_const())).as_pointer())
            == ({ (*a.borrow()).element(0_usize) })
    );
    (Indirection::indirection((it_a.as_pointer()).bind_lvalue_const()))
        .as_pointer()
        .write(10);
    assert!((({ (*b.borrow()).element(0_usize) }).read()) == 10);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_0()
    };
    {
        test_1()
    };
    {
        test_2()
    };
    return 0;
}
pub fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_4(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_5(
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
pub fn allocator_construct_6(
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
pub fn allocator_destroy_7(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_operator_EqualEqual_8(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn __cpp2rust_init_globals() {}
