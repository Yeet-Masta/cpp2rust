extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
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
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
