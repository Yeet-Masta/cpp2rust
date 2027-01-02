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
pub fn f_1(mut x: isize) -> i64 {
    return x as i64;
}
pub fn g_2(mut x: i64) -> isize {
    return x as isize;
}
pub fn h_3(a: LvalueRef<Const<Ptr<i32>>>, b: Ptr<i32>) -> i64 {
    let a = a.const_cast();
    return ((a.read()) - (b).clone()) as i64;
}
pub fn h_4(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> i64 {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        __normal_iterator_operator_Minus_5(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) as i64;
}
pub fn k_6(mut a: Ptr<i32>, mut b: Ptr<i32>) -> i64 {
    return (b - a) as i64;
}
pub fn m_7(v: LvalueRef<CxxVector<i32>>) -> i64 {
    let v = v.as_pointer();
    return ({
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(__tmp_1 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))),
            temporary!(__tmp_3 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))),
        ) {
            (__tmp_0, __tmp_2) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((__tmp_0).clone()).bind_lvalue_const(),
                    ((__tmp_2).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }
    }) as i64;
}
pub fn n_8(v: LvalueRef<CxxVector<i32>>) -> isize {
    let v = v.as_pointer();
    object!(b, RandomAccessIterator<i32>, |b| Constructor::construct(
        b.clone(),
        (
            (({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer())
                .bind_lvalue_const(),
        )
    ));
    return {
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_4 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
            __normal_iterator_operator_Minus_5(
                LvalueRef::bind(__tmp_4.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i64
    } as isize;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<Box<[i32]>> = Rc::new(RefCell::new((0..4).map(|_| 0_i32).collect::<Box<[i32]>>()));
    object!(v, CxxVector<i32>, |v| CxxVector::construct(
        v.clone(),
        (3_usize,)
    ));
    object!(b, RandomAccessIterator<i32>, |b| Constructor::construct(
        b.clone(),
        ((({ Rc::new(RefCell::new((*v.borrow()).begin())) }).as_pointer()).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_5: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%ld %td %td %ld %ld %td %td\n",
            { f_1(3_isize,) },
            { g_2(4_i64,) },
            {
                temporary!(__tmp_5 = Rc::new(RefCell::new(x.decay().offset((3) as isize))));
                h_3(LvalueRef::bind(__tmp_5.as_pointer()), x.decay())
            },
            { k_6(x.decay(), x.decay().offset((4) as isize),) },
            { m_7(LvalueRef::bind(v.as_pointer()),) },
            { n_8(LvalueRef::bind(v.as_pointer()),) },
            {
                temporary!(__tmp_6 = Rc::new(RefCell::new((*v.borrow()).end())));
                h_4(
                    LvalueRef::bind(__tmp_6.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            }
        )
    };
    0
}
pub fn __normal_iterator_operator_Minus_5(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_9,
                Constructor::construct(__tmp_9.as_pointer(), (((b).clone()).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_8,
                Constructor::construct(__tmp_8.as_pointer(), (((a).clone()).bind_lvalue_const(),))
            ),)
            {
                (__tmp_7,) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        ((__tmp_7).clone()).bind_lvalue_const(),
                        (__tmp_9.as_pointer()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }
        }
    };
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
