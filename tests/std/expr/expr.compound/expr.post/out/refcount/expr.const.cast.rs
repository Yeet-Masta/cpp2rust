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
#[byte_size(4)]
pub struct p4_reference_const_cast_Pair {
    #[offset(0)]
    pub x: i32,
}
pub fn take_0(r: RvalueRef<i32>) {
    let r = r.as_pointer();
    r.write(8);
}
pub fn test_1() {
    let v: Value<i32> = Rc::new(RefCell::new(1));
    let cr: Ptr<i32> = v.as_pointer();
    cr.write(2);
    assert!({ (*v.borrow()) == 2 });
    {
        take_0(RvalueRef::bind((cr).clone()))
    };
    assert!({ (*v.borrow()) == 8 });
    let pair: Value<p4_reference_const_cast_Pair> =
        Rc::new(RefCell::new(p4_reference_const_cast_Pair { x: 1 }));
    let cpair: Ptr<p4_reference_const_cast_Pair> = pair.as_pointer();
    field!(cpair, x).write(2);
    assert!({ (*pair.borrow()).x } == 2);
    object!(vec_, CxxVector<i32>, |vec_| CxxVector::construct(
        vec_.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1,])))).decay(),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let cvec: Ptr<CxxVector<i32>> = vec_.as_pointer();
    CxxVector::push_back(((cvec).clone()).bind_lvalue(), 2);
    assert!({ (*vec_.borrow()).size() == 2_usize });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_1()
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
pub fn __cpp2rust_init_globals() {}
