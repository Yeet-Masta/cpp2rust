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
    object!(mut v, CxxVector<u64>, |v| CxxVector::construct(
        v,
        (3_usize, 5_u64)
    ));
    let mut n: usize = 2_usize;
    object!(w, CxxVector<u64>, |w| CxxVector::construct(
        w.clone(),
        (n, n as u64)
    ));
    object!(mut x, CxxVector<u64>, |x| CxxVector::construct(x, (n,)));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_fill(
            (w.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::construct(
                    __tmp_0.as_pointer(),
                    (
                        (({ Rc::new(RefCell::new((*w.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            n,
            n as u64,
        )
    };
    CxxVector::assign_fill(
        (w.as_pointer()).bind_lvalue(),
        n,
        (n).wrapping_add(1_usize) as u64,
    );
    object!(mut y, CxxVector<i32>, |y| CxxVector::construct(
        y,
        (3_usize, 5)
    ));
    printf!(
        b"%zu %zu %zu %zu\n",
        (v).size(),
        { (*w.borrow()).size() },
        ({ (*w.borrow()).element(0_usize) }).read(),
        ((x).size()).wrapping_add((y).size())
    );
    0
}
pub fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<u64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<u64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<u64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<u64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u64>() as u64) as usize;
}
pub fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<u64>>,
    mut object: Ptr<u64>,
    args: LvalueRef<Const<u64>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_5(_a0: LvalueRef<CxxAllocator<u64>>, mut object: Ptr<u64>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u64>();
        (__p.clone()).write(0_u64);
        __p
    };
}
pub fn allocator_construct_6(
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
pub fn allocator_construct_7(
    _a0: LvalueRef<CxxAllocator<u64>>,
    mut object: Ptr<u64>,
    args: RvalueRef<u64>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_8(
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
pub fn allocator_destroy_9(_a0: LvalueRef<CxxAllocator<u64>>, mut object: Ptr<u64>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_10(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {}
