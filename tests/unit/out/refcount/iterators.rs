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
    let x: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"hello")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_x = DestroyGuard::new(&x);
    {
        let __begin1: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec(x.decay())));
        let __end1: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((x.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let c: Ptr<i8> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            c.with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec(x.decay())));
        let __end1: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((x.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let c: Ptr<i8> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            printf!(b"%c\n", (c.read()) as i32);
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec(x.decay())));
        let __end1: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((x.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: i8 = (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .read();
            printf!(b"%c\n", c as i32);
        }
    }
    object!(mut v, CxxVector<Ptr<i32>>, |v| CxxVector::construct(v, ()));
    CxxVector::push_back(&mut v, Ptr::alloc(2));
    CxxVector::push_back(&mut v, Ptr::alloc(3));
    {
        let __begin1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut p: Ptr<i32> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            printf!(b"%d\n", p.read());
        }
    }
    return 0;
}
pub fn allocator_allocate_0(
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
pub fn allocator_max_size_1(_a0: LvalueRef<Const<CxxAllocator<Ptr<i32>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_construct_2(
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
pub fn allocator_destroy_3(_a0: LvalueRef<CxxAllocator<Ptr<i32>>>, mut object: Ptr<Ptr<i32>>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {}
