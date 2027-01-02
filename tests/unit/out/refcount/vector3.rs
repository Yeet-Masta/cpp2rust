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
    object!(mut v, CxxVector<CxxVector<i32>>, |v| CxxVector::construct(
        v,
        ()
    ));
    CxxVector::resize(&mut v, 2_usize);
    CxxVector::resize(((v).element(0_usize)).bind_lvalue(), 2_usize);
    CxxVector::resize(((v).element(1_usize)).bind_lvalue(), 1_usize);
    ({ (*(v).element(0_usize).upgrade().deref()).element(0_usize) }).write(1);
    ({ (*(v).element(0_usize).upgrade().deref()).element(1_usize) }).write(5);
    ({ (*(v).element(1_usize).upgrade().deref()).element(0_usize) }).write(6);
    {
        let __begin1: Value<RandomAccessIterator<CxxVector<i32>>> =
            Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<CxxVector<i32>>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let v2: Ptr<CxxVector<i32>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                let __begin2: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new((*v2.upgrade().deref()).begin()));
                let __end2: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new((*v2.upgrade().deref()).end()));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let i: Ptr<i32> =
                        (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    i.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                }
            }
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<CxxVector<i32>>> =
            Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<CxxVector<i32>>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let v2: Ptr<CxxVector<i32>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                let __begin2: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new((*v2.upgrade().deref()).begin()));
                let __end2: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new((*v2.upgrade().deref()).end()));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let mut i: i32 =
                        (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                            .as_pointer()
                            .read();
                    printf!(b"%d\n", i + 3);
                }
            }
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<CxxVector<i32>>> =
            Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<CxxVector<i32>>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            object!(mut v2, CxxVector<i32>, |v2| CxxVector::construct(
                v2,
                (
                    ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                        .as_pointer())
                    .bind_lvalue_const(),
                )
            ));
            {
                let __begin2: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new((v2).begin()));
                let __end2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v2).end()));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let mut i: i32 =
                        (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                            .as_pointer()
                            .read();
                    printf!(b"%d\n", i);
                }
            }
        }
    }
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
    self_: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<CxxVector<i32>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<CxxVector<i32>> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<CxxVector<i32>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: Ptr<CxxVector<i32>>,
) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<CxxVector<i32>>();
        CxxVector::construct(__p.clone(), ());
        __p
    };
}
pub fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: Ptr<CxxVector<i32>>,
    args: RvalueRef<CxxVector<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<CxxVector<i32>>();
        CxxVector::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
}
pub fn allocator_construct_6(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(0_i32);
        __p
    };
}
pub fn allocator_construct_7(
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
pub fn allocator_construct_8(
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
pub fn allocator_destroy_9(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_10(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: Ptr<CxxVector<i32>>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn __cpp2rust_init_globals() {}
