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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct M {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(4)]
    pub a: Box<[i32]>,
    #[offset(16)]
    pub d: f64,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut m: AnyPtr = libcc2rs::c_malloc((4096_usize));
    let mut a: Ptr<Box<[i32]>> = {
        let __p = (m).reinterpret_cast::<i32>().to_array(6);
        (__p.clone()).write(Box::<[i32]>::from(std::array::from_fn::<_, 6, _>(|_| {
            0_i32
        })));
        __p
    };
    elem!((a).decay(), 5_usize).write(5);
    elem!((a).decay(), 0_usize).write(1);
    {
        {
            match (
                match (
                    {
                        let mut __tmp_2 = { ((6) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_2)));
                        libcc2rs::cout()
                    },
                    {
                        (({ array_back_0(LvalueRef::bind((a).clone())) })
                            .as_pointer()
                            .read())
                    },
                ) {
                    (__tmp_1, mut __tmp_3) => {
                        __tmp_1.with_mut(|__v: &mut Stream| __v.put((__tmp_3)));
                        (__tmp_1).clone()
                    }
                },
                {
                    (({ array_at_1(LvalueRef::bind((a).clone()), 0_usize) })
                        .as_pointer()
                        .read())
                },
            ) {
                (__tmp_0, mut __tmp_4) => {
                    __tmp_0.with_mut(|__v: &mut Stream| __v.put((__tmp_4)));
                }
            };
            {
                let mut __tmp_5 = { (elem!(m.reinterpret_cast::<i32>(), 5).read()) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_5)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let mut b: Ptr<Box<[i16]>> = {
        let __p = ((m.reinterpret_cast::<i8>().offset((64) as isize)).to_any())
            .reinterpret_cast::<i16>()
            .to_array(3);
        (__p.clone()).write(Box::<[i16]>::from(([1_i16, 2_i16, 3_i16])));
        __p
    };
    let mut s: i32 = 0;
    {
        let __begin1: Value<Ptr<i16>> = Rc::new(RefCell::new(
            ({ array_begin_2(LvalueRef::bind((b).clone())) }),
        ));
        let __end1: Value<Ptr<i16>> = Rc::new(RefCell::new(
            ({ array_end_3(LvalueRef::bind((b).clone())) }),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i16 = ((*__begin1.borrow()).read());
            s += (x as i32);
        }
    }
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((s)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let mut c: Ptr<Box<[i32]>> = m.reinterpret_cast::<i32>().to_array(2);
    elem!(c.offset((2) as isize).decay(), 1_usize).write(9);
    {
        {
            {
                let mut __tmp_6 = { (elem!((a).decay(), 5_usize).read()) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_6)));
            };
            {
                let mut __tmp_7 = { (((c.offset((2) as isize)) - (c).clone()) as i64) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_7)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let mut q: Ptr<M> = {
        let __p =
            ((m.reinterpret_cast::<i8>().offset((128) as isize)).to_any()).reinterpret_cast::<M>();
        (__p.clone()).write(M {
            a: Box::<[i32]>::from(([1, 2, 3, 4])),
            d: 2.5_f64,
        });
        __p
    };
    {
        elem!(field_ref!(q, a).decay(), 2_usize).with_mut(|__v| *__v = *__v + 4)
    };
    {
        {
            {
                let mut __tmp_8 = { (elem!(field_ref!(q, a).decay(), 2_usize).read()) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_8)));
            };
            {
                let mut __tmp_9 = { q.with(|__s| __s.d) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_9)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let mut r: Ptr<Box<[i32]>> = m.reinterpret_cast::<i32>().to_array(3);
    {
        {
            let mut __tmp_10 = { (elem!(r.offset((1) as isize).decay(), 2).read()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_10)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    libcc2rs::c_free(((m).clone()));
    0
}
pub fn array_begin_2(self_: LvalueRef<Box<[i16]>>) -> Ptr<i16> {
    let self_ = self_.as_pointer();
    return (self_.decay());
}
pub fn array_end_3(self_: LvalueRef<Box<[i16]>>) -> Ptr<i16> {
    let self_ = self_.as_pointer();
    return (self_.decay()).offset((3_u64) as isize);
}
pub fn array_at_1(self_: LvalueRef<Box<[i32]>>, mut n: usize) -> LvalueRef<i32> {
    let self_ = self_.as_pointer();
    if (n >= (6_u64 as usize)) {
        std::process::abort();
    }
    return LvalueRef::bind(self_.decay().offset(n));
}
pub fn array_back_0(self_: LvalueRef<Box<[i32]>>) -> LvalueRef<i32> {
    let self_ = self_.as_pointer();
    return LvalueRef::bind(self_.decay().offset((6_u64 as u64).wrapping_sub(1_u64)));
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
