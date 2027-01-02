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
    let mut a: u8 = 15_u8;
    let r: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([Default::default(); 3])));
    (*r.borrow_mut())[(1) as usize] = 4_u8;
    {
        match (
            {
                match (
                    {
                        match (
                            {
                                {
                                    let mut __tmp_3 = { { to_integer_0((a) | (240_u8)) } };
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_3));
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                    libcc2rs::cout()
                                }
                            },
                            { { to_integer_0(({ (*r.borrow())[(1) as usize] }) | (a)) } },
                        ) {
                            (__tmp_2, mut __tmp_4) => {
                                __tmp_2.with_mut(|__v: &mut Stream| __v.put(__tmp_4));
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                            libcc2rs::cout()
                        }
                    },
                    { { to_integer_0((!(a)) & ({ (*r.borrow())[(1) as usize] })) } },
                ) {
                    (__tmp_1, mut __tmp_5) => {
                        __tmp_1.with_mut(|__v: &mut Stream| __v.put(__tmp_5));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    libcc2rs::cout()
                }
            },
            { { to_integer_1((!(a)) ^ ({ (*r.borrow())[(1) as usize] })) } },
        ) {
            (__tmp_0, mut __tmp_6) => {
                __tmp_0.with_mut(|__v: &mut Stream| __v.put(__tmp_6));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        ((*r.borrow_mut())[(1) as usize]) |= a;
    };
    {
        let mut __tmp_7 = { (*r.borrow())[(1) as usize] };
        ((*r.borrow_mut())[(2) as usize]) ^= __tmp_7;
    };
    {
        {
            ((*r.borrow_mut())[(2) as usize]) &= 6_u8;
        };
        {
            ((*r.borrow_mut())[(2) as usize]) |= 64_u8;
        }
    };
    object!(mut v, CxxVector<u8>, |v| CxxVector::construct(
        v,
        (3_usize, 1_u8)
    ));
    match (
        { ((((v).element(1_usize).read()) as u32) << (3)) as u8 },
        (v).element(0_usize),
    ) {
        (mut __tmp_8, __tmp_9) => __tmp_9.with_mut(|__b0| {
            (*__b0) |= __tmp_8;
        }),
    };
    let x: Ptr<u8> = match ({ a }, (v).element(2_usize)) {
        (mut __tmp_10, __tmp_11) => __tmp_11.with_mut(|__b0| {
            (*__b0) ^= __tmp_10;
            (__tmp_11).clone()
        }),
    };
    let __rhs = !(x.read());
    x.write(__rhs);
    {
        let __begin1: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut b: u8 = (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .read();
            {
                {
                    let mut __tmp_12 = { { to_integer_0(b) } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_12));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
    }
    {
        match (
            {
                {
                    let mut __tmp_14 = { { to_integer_0({ (*r.borrow())[(1) as usize] }) } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_14));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    libcc2rs::cout()
                }
            },
            { { to_integer_0({ (*r.borrow())[(2) as usize] }) } },
        ) {
            (__tmp_13, mut __tmp_15) => {
                __tmp_13.with_mut(|__v: &mut Stream| __v.put(__tmp_15));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
}
pub fn to_integer_0(mut b: u8) -> i32 {
    return b as i32;
}
pub fn to_integer_1(mut b: u8) -> u32 {
    return b as u32;
}
pub fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<u8>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<u8> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<u8> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<u8>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u8>() as u64) as usize;
}
pub fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<u8>>,
    mut object: Ptr<u8>,
    args: LvalueRef<Const<u8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u8>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<u8>>,
    mut object: Ptr<u8>,
    args: RvalueRef<u8>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u8>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<u8>>, mut object: Ptr<u8>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {}
