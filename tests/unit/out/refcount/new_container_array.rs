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
    let mut n: i32 = 3;
    let mut p: Ptr<CxxVector<i32>> = Ptr::alloc_array(
        (0..(n as usize))
            .map(|_| CxxVector::zero_init())
            .collect::<Box<[CxxVector<i32>]>>(),
    );
    CxxVector::push_back((p.offset((1) as isize)).bind_lvalue(), 2);
    {
        match (
            {
                let mut __tmp_1 = { ((*elem!(p, 1).upgrade().deref()).size()) as u64 };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_1));
                libcc2rs::cout()
            },
            { ((*elem!(p, 0).upgrade().deref()).size()) as u64 },
        ) {
            (__tmp_0, mut __tmp_2) => {
                __tmp_0.with_mut(|__v: &mut Stream| __v.put(__tmp_2));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        let __p = (p).clone();
        if !__p.is_null() {
            for __i in (0..__p.len()).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
            }
            __p.delete();
        }
    };
    let mut q: Ptr<CxxVector<Vec<i8>>> = Ptr::alloc_array(
        (0..(n as usize))
            .map(|_| CxxVector::zero_init())
            .collect::<Box<[CxxVector<Vec<i8>>]>>(),
    );
    {
        temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (q.offset((2) as isize)).bind_lvalue(),
            (temporary!(
                __tmp_3 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            ))
            .bind_rvalue(),
        )
    };
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_str(&string_bytes(
                    &(*({ (*elem!(q, 2).upgrade().deref()).element(0_usize) })
                        .upgrade()
                        .deref()),
                ))
            });
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        let __p = (q).clone();
        if !__p.is_null() {
            for __i in (0..__p.len()).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
            }
            __p.delete();
        }
    };
    0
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
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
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
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: RvalueRef<Vec<i8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        __p
    };
}
pub fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_7(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn __cpp2rust_init_globals() {}
