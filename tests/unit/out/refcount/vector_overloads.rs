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
pub fn reduce_1(v: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>) -> i32 {
    let v: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(v));
    let mut r: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while i < 4 {
            'for_body: {
                r += (*v.borrow()).lanes[(i) as usize];
            }
            i.prefix_inc();
        }
    }
    return r;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Color {
    #[offset(0)]
    #[byte_size(16)]
    pub c: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
}
impl Color {
    pub fn operator_mul(this: LvalueRef<Const<Self>>, mut s: f32) -> Color {
        let this = this.const_cast();
        return Color {
            c: ((*this.upgrade().deref()).c
                * <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::splat(s)),
        };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i32; 4],
            ::libcc2rs::Align16,
        >>::new([1, 2, 3, 4])));
    let b: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i32; 4],
            ::libcc2rs::Align16,
        >>::new([4, 3, 2, 1])));
    let m: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
        (((*a.borrow()).clone()).lanes_gt((*b.borrow()).clone()))
            .select((*a.borrow()).clone(), (*b.borrow()).clone()),
    ));
    {
        match (
            {
                {
                    {
                        {
                            {
                                let mut __tmp_1 = { (*m.borrow()).lanes[(0) as usize] };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_1));
                            };
                            {
                                let mut __tmp_2 = { (*m.borrow()).lanes[(1) as usize] };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_2));
                            }
                        };
                        {
                            let mut __tmp_3 = { (*m.borrow()).lanes[(2) as usize] };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_3));
                        }
                    };
                    {
                        let mut __tmp_4 = { (*m.borrow()).lanes[(3) as usize] };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_4));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    libcc2rs::cout()
                }
            },
            { { reduce_1({ (*a.borrow()).clone() }) } },
        ) {
            (__tmp_0, mut __tmp_5) => {
                __tmp_0.with_mut(|__v: &mut Stream| __v.put(__tmp_5));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let n: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
        ((*a.borrow()) - <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::splat(1))
            .lanes_eq(Default::default()),
    ));
    {
        {
            {
                let mut __tmp_6 = { (*n.borrow()).lanes[(0) as usize] };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_6));
            };
            {
                let mut __tmp_7 = { (*n.borrow()).lanes[(1) as usize] };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_7));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let c: Value<Color> = Rc::new(RefCell::new(Color {
        c: <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::new([1_f32, 2_f32, 3_f32, 4_f32]),
    }));
    let __rhs = { Color::operator_mul(LvalueRef::bind(c.as_pointer()), 2_f32) };
    (*c.borrow_mut()) = __rhs;
    {
        {
            let mut __tmp_8 = { (*c.borrow()).c.lanes[(3) as usize] };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_8));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(
        mut list,
        (CxxVector<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>),
        |list| CxxVector::construct(list, (3_usize, { (*a.borrow()).clone() }))
    );
    let __rhs = (*b.borrow()).clone();
    {
        (list).element(1_usize).with_mut(|__v| *__v = *__v + __rhs)
    };
    {
        {
            {
                match (
                    {
                        let mut __tmp_10 = { ((list).element(1_usize).read()).lanes[(0) as usize] };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_10));
                        libcc2rs::cout()
                    },
                    { ((list).element(2_usize).read()).lanes[(0) as usize] },
                ) {
                    (__tmp_9, mut __tmp_11) => {
                        __tmp_9.with_mut(|__v: &mut Stream| __v.put(__tmp_11));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put(
                        (::std::mem::size_of::<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>()
                            as u64),
                    )
                });
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let k: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*a.borrow()).clone()));
    let f: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let k: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
                Rc::new(RefCell::new((*k.borrow()).clone()));
        },
        |mut i: i32| -> i32 {
            return (*k.borrow()).lanes[(i) as usize];
        }
    )));
    {
        {
            let mut __tmp_12 = { { (*f.borrow()).call(2) } };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_12));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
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
