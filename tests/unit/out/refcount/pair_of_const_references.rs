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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct S {
    #[offset(0)]
    #[byte_size(24)]
    pub k: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub v: CxxVector<Vec<i8>>,
}
impl S {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<S>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct((field_ptr!(this, k)), ((field_ptr!(_a0, k)).bind_rvalue(),));
        CxxVector::construct((field_ptr!(this, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(
            (field_ptr!(this, k)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2])))).decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
        {
            temporary!(__tmp_0: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
            CxxVector::construct(
                (field_ptr!(this, v)),
                (((Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_0 = Rc::new(RefCell::new(Box::<[_]>::from([
                            {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            },
                            {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            },
                        ])))
                    )
                    .decay()),
                    2,
                ))))
                .as_pointer())
                .bind_parameter_object(),),
            )
        };
    }
}
pub fn at_0(
    __return: Ptr<(
        Value<LvalueRef<Const<i32>>>,
        Value<LvalueRef<Const<Vec<i8>>>>,
    )>,
    s: LvalueRef<Const<S>>,
    mut i: i32,
) {
    let s = s.const_cast();
    __return.write((
        Rc::new(RefCell::new(
            ({ ((*s.upgrade().deref()).k).element((i as usize)) }).bind_lvalue_const(),
        )),
        Rc::new(RefCell::new(
            ({ ((*s.upgrade().deref()).v).element((i as usize)) }).bind_lvalue_const(),
        )),
    ));
    return;
}
pub fn mut_1(
    __return: Ptr<(Value<LvalueRef<Const<i32>>>, Value<LvalueRef<Vec<i8>>>)>,
    s: LvalueRef<S>,
    mut i: i32,
) {
    let s = s.as_pointer();
    __return.write((
        Rc::new(RefCell::new(
            ({ ((*s.upgrade().deref()).k).element((i as usize)) }).bind_lvalue_const(),
        )),
        Rc::new(RefCell::new(
            ({ ((*s.upgrade().deref()).v).element((i as usize)) }).bind_lvalue(),
        )),
    ));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S::constructor_1());
    object!(
        __decomp_2,
        (
            (
                Value<LvalueRef<Const<i32>>>,
                Value<LvalueRef<Const<Vec<i8>>>>
            )
        ),
        |__decomp_2| ({ at_0(__decomp_2.clone(), LvalueRef::bind(s.as_pointer()), 0,) })
    );
    let a: Ptr<i32> =
        ({ (*__decomp_2.borrow()).get_value::<0>().as_pointer() }).with(|__r| __r.const_cast());
    let b: Ptr<Vec<i8>> =
        ({ (*__decomp_2.borrow()).get_value::<1>().as_pointer() }).with(|__r| __r.const_cast());
    {
        {
            {
                let mut __tmp_1 = { (a.read()) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_1)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes((&(*b.upgrade().deref()))))
                });
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        object!(
            __decomp_3,
            (
                (
                    Value<LvalueRef<Const<i32>>>,
                    Value<LvalueRef<Const<Vec<i8>>>>
                )
            ),
            |__decomp_3| ({ at_0(__decomp_3.clone(), LvalueRef::bind(s.as_pointer()), 1,) })
        );
        let k: Ptr<i32> =
            ({ (*__decomp_3.borrow()).get_value::<0>().as_pointer() }).with(|__r| __r.const_cast());
        let v: Ptr<Vec<i8>> =
            ({ (*__decomp_3.borrow()).get_value::<1>().as_pointer() }).with(|__r| __r.const_cast());
        {
            {
                {
                    let mut __tmp_2 = { (k.read()) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_2)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*v.upgrade().deref()))))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
    }
    object!(
        __decomp_4,
        ((Value<LvalueRef<Const<i32>>>, Value<LvalueRef<Vec<i8>>>)),
        |__decomp_4| ({ mut_1(__decomp_4.clone(), LvalueRef::bind(s.as_pointer()), 1,) })
    );
    let k: Ptr<i32> =
        ({ (*__decomp_4.borrow()).get_value::<0>().as_pointer() }).with(|__r| __r.const_cast());
    let v: Ptr<Vec<i8>> =
        ({ (*__decomp_4.borrow()).get_value::<1>().as_pointer() }).with(|__r| __r.as_pointer());
    {
        let __s = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
        v.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
    };
    {
        match (
            {
                let mut __tmp_4 = { (k.read()) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_4)));
                libcc2rs::cout()
            },
            { (*({ ((*s.borrow()).v).element((1_usize)) }).upgrade().deref()).clone() },
        ) {
            (__tmp_3, mut __tmp_5) => {
                __tmp_3.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_5))));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(
        p,
        ((Value<LvalueRef<Const<i32>>>, Value<LvalueRef<Vec<i8>>>)),
        |p| ({ mut_1(p.clone(), LvalueRef::bind(s.as_pointer()), 0,) })
    );
    {
        let __s = (Ptr::<i8>::from_string_literal(b"q")).to_c_bytes();
        (*p.borrow())
            .1
            .borrow()
            .as_pointer()
            .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
    };
    {
        match (
            {
                {
                    let mut __tmp_7 = { ((*p.borrow()).0.borrow().const_cast().read()) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_7)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(
                            (&(*(*p.borrow()).1.borrow().as_pointer().upgrade().deref())),
                        ))
                    });
                    libcc2rs::cout()
                }
            },
            { (*({ ((*s.borrow()).v).element((0_usize)) }).upgrade().deref()).clone() },
        ) {
            (__tmp_6, mut __tmp_8) => {
                __tmp_6.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_8))));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(
        c,
        (
            (
                Value<LvalueRef<Const<i32>>>,
                Value<LvalueRef<Const<Vec<i8>>>>
            )
        ),
        |c| Constructor::construct((c.clone()), ((p.as_pointer()).bind_lvalue_const(),))
    );
    {
        match (
            {
                let mut __tmp_10 = { ((*c.borrow()).0.borrow().const_cast().read()) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_10)));
                libcc2rs::cout()
            },
            { (((*(*c.borrow()).1.borrow().const_cast().upgrade().deref()).len() - 1) as u64) },
        ) {
            (__tmp_9, mut __tmp_11) => {
                __tmp_9.with_mut(|__v: &mut Stream| __v.put((__tmp_11)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(copy, ((Value<i32>, Value<Vec<i8>>)), |copy| {
        Constructor::construct((copy.clone()), ((c.as_pointer()).bind_lvalue_const(),))
    });
    {
        let __s = (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
        (*(*copy.borrow()).1.borrow_mut()).append_chars(&__s);
    };
    {
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes((&(*(*copy.borrow()).1.borrow()))))
                });
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes(
                        (&(*(*c.borrow()).1.borrow().const_cast().upgrade().deref())),
                    ))
                });
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
