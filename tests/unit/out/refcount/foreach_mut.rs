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
    object!(mut v1, CxxVector<i32>, |v1| CxxVector::construct(v1, ()));
    CxxVector::push_back(&mut v1, 1);
    CxxVector::push_back(&mut v1, 2);
    CxxVector::push_back(&mut v1, 3);
    let mut sum: i32 = 0;
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v1).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v1).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            sum += *x.prefix_inc();
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v1).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v1).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            sum += x;
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v1).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v1).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<i32> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                x.with_mut(|__v| *__v = *__v + 10)
            };
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v1).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v1).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<i32> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            sum += x.read();
        }
    }
    object!(mut v2, CxxVector<Ptr<i32>>, |v2| CxxVector::construct(
        v2,
        ()
    ));
    CxxVector::push_back(&mut v2, (v1).element(0_usize));
    CxxVector::push_back(&mut v2, (v1).element(1_usize));
    CxxVector::push_back(&mut v2, (v1).element(2_usize));
    {
        let __begin1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v2).begin()));
        let __end1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v2).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut p: Ptr<i32> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            {
                p.with_mut(|__v| *__v = *__v + 5)
            };
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v2).begin()));
        let __end1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v2).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut p: Ptr<i32> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            sum += p.read();
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v2).begin()));
        let __end1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v2).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut p: Ptr<i32> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            {
                p.with_mut(|__v| *__v = *__v + 5)
            };
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v2).begin()));
        let __end1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v2).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut p: Ptr<i32> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            sum += p.read();
        }
    }
    assert!(sum == 168);
    return 0;
}
pub fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<Ptr<i32>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Ptr<i32>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Ptr<i32>> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<Ptr<i32>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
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
pub fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<Ptr<i32>>>,
    mut object: Ptr<Ptr<i32>>,
    args: RvalueRef<Ptr<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Ptr<i32>>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_7(_a0: LvalueRef<CxxAllocator<Ptr<i32>>>, mut object: Ptr<Ptr<i32>>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {}
