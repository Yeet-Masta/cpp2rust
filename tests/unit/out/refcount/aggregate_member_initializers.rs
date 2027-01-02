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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct P {
    #[offset(0)]
    pub w: i32,
    #[offset(4)]
    pub h: i32,
    #[offset(8)]
    pub area: i32,
    #[offset(16)]
    #[byte_size(32)]
    pub label: Vec<i8>,
    #[offset(48)]
    #[byte_size(8)]
    pub self_: Ptr<P>,
    #[offset(56)]
    pub t: i32,
}
impl P {
    pub fn twice(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, area).read() * 2;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<P>) {
        let _a0 = _a0.as_pointer();
        field!(this, w).write({ (*_a0.upgrade().deref()).w });
        field!(this, h).write({ (*_a0.upgrade().deref()).h });
        field!(this, area).write({ (*_a0.upgrade().deref()).area });
        field!(this, label)
            .write(field!(_a0, label).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, self_).write({ (*_a0.upgrade().deref()).self_.clone() });
        field!(this, t).write({ (*_a0.upgrade().deref()).t });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, w).write(0_i32);
        field!(this, h).write(0_i32);
        field!(this, area).write(field!(this, w).read() * field!(this, h).read());
        field!(this, label).write({ temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = (Ptr::<i8 >::from_string_literal(b"p" ) ).to_c_bytes(); __s.extend_from_slice( &(*temporary!(__tmp_0 = Rc::new(RefCell::new(i32::format_into( field!(this , area).read()  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref())  ); __s} } );
        field!(this, self_).write((this).clone());
        field!(this, t).write({ P::twice(LvalueRef::bind(this.clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct In {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
impl In {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, a).write(0_i32);
        field!(this, b).write(field!(this, a).read() + 1);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Out {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    #[byte_size(8)]
    pub in_: In,
    #[offset(12)]
    #[byte_size(8)]
    pub in2: In,
    #[offset(20)]
    pub s: i32,
}
impl Out {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, x).write(0_i32);
        {
            (field_ptr!(field_ptr!(this, in_), a)).write(field!(this, x).read());
            {
                let (__field, this) = (field_ptr!(field_ptr!(this, in_), b), field_ptr!(this, in_));
                (__field.clone()).write(field!(this, a).read() + 1);
            }
        };
        {
            (field_ptr!(field_ptr!(this, in2), a)).write(field!(field!(this, in_), b).read());
            {
                let (__field, this) = (field_ptr!(field_ptr!(this, in2), b), field_ptr!(this, in2));
                (__field.clone()).write(field!(this, a).read() + 1);
            }
        };
        field!(this, s)
            .write(field!(field!(this, in_), b).read() + field!(field!(this, in2), b).read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct L {
    #[offset(0)]
    pub k: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub f: FnPtr<fn(i32) -> i32>,
    #[offset(16)]
    pub r: i32,
}
impl L {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, k).write(0_i32);
        field!(this, f).write(FnPtr::<fn(i32) -> i32>::new(|mut q: i32| -> i32 {
            {
                return q;
            }
        }));
        field!(this, r).write({
            ({
                (lambda!(
                    {
                        let this_: Value<Ptr<L>> = Rc::new(RefCell::new((this).clone()));
                    },
                    || -> i32 {
                        return field!(*this_.borrow(), k).read() + 1;
                    }
                ))
                .clone()
            })
            .call()
        });
    }
}
pub fn make_2(__return: Ptr<P>, mut n: i32) {
    {
        (field_ptr!(__return.clone(), w)).write(n);
        (field_ptr!(__return.clone(), h)).write(n + 1);
        {
            let (__field, this) = (field_ptr!(__return.clone(), area), __return.clone());
            (__field.clone()).write(field!(this, w).read() * field!(this, h).read());
        }
        {
            let (__field, this) = (field_ptr!(__return.clone(), label), __return.clone());
            (__field.clone()).write({ temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = (Ptr::<i8 >::from_string_literal(b"p" ) ).to_c_bytes(); __s.extend_from_slice( &(*temporary!(__tmp_1 = Rc::new(RefCell::new(i32::format_into( field!(this , area).read()  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref())  ); __s} } ) ;
        }
        {
            let (__field, this) = (field_ptr!(__return.clone(), self_), __return.clone());
            (__field.clone()).write((this).clone());
        }
        {
            let (__field, this) = (field_ptr!(__return.clone(), t), __return.clone());
            (__field.clone()).write({ P::twice(LvalueRef::bind(this.clone())) });
        }
    };
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(96)]
pub struct H {
    #[offset(0)]
    #[byte_size(64)]
    pub p: P,
    #[offset(64)]
    pub n: i32,
    #[offset(68)]
    #[byte_size(24)]
    pub o: Out,
}
impl H {
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        {
            (field_ptr!(field_ptr!(this, p), w)).write(n);
            (field_ptr!(field_ptr!(this, p), h)).write(2);
            {
                let (__field, this) = (field_ptr!(field_ptr!(this, p), area), field_ptr!(this, p));
                (__field.clone()).write(field!(this, w).read() * field!(this, h).read());
            }
            {
                let (__field, this) = (field_ptr!(field_ptr!(this, p), label), field_ptr!(this, p));
                (__field.clone()).write({ temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = (Ptr::<i8 >::from_string_literal(b"p" ) ).to_c_bytes(); __s.extend_from_slice( &(*temporary!(__tmp_2 = Rc::new(RefCell::new(i32::format_into( field!(this , area).read()  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref())  ); __s} } ) ;
            }
            {
                let (__field, this) = (field_ptr!(field_ptr!(this, p), self_), field_ptr!(this, p));
                (__field.clone()).write((this).clone());
            }
            {
                let (__field, this) = (field_ptr!(field_ptr!(this, p), t), field_ptr!(this, p));
                (__field.clone()).write({ P::twice(LvalueRef::bind(this.clone())) });
            }
        };
        field!(this, n).write(field!(field!(this, p), area).read());
        {
            (field_ptr!(field_ptr!(this, o), x)).write(field!(this, n).read());
            {
                let (__field, this) = (field_ptr!(field_ptr!(this, o), in_), field_ptr!(this, o));
                {
                    (field_ptr!(__field.clone(), a)).write(field!(this, x).read());
                    {
                        let (__field, this) = (field_ptr!(__field.clone(), b), __field.clone());
                        (__field.clone()).write(field!(this, a).read() + 1);
                    }
                };
            }
            {
                let (__field, this) = (field_ptr!(field_ptr!(this, o), in2), field_ptr!(this, o));
                {
                    (field_ptr!(__field.clone(), a)).write(field!(field!(this, in_), b).read());
                    {
                        let (__field, this) = (field_ptr!(__field.clone(), b), __field.clone());
                        (__field.clone()).write(field!(this, a).read() + 1);
                    }
                };
            }
            {
                let (__field, this) = (field_ptr!(field_ptr!(this, o), s), field_ptr!(this, o));
                (__field.clone()).write(
                    field!(field!(this, in_), b).read() + field!(field!(this, in2), b).read(),
                );
            }
        };
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<H>) {
        let _a0 = _a0.as_pointer();
        P::constructor_3(field_ptr!(this, p), RvalueRef::bind(field_ptr!(_a0, p)));
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
        field!(this, o).write({ (*_a0.upgrade().deref()).o });
    }
}
pub fn sum_3(o: LvalueRef<Const<Out>>) -> i32 {
    let o = o.const_cast();
    return field!(o, s).read();
}
thread_local!(
    pub static g_4: Value<Out> = Rc::new(RefCell::new({
        let __v: Value<Out> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            (field_ptr!(__v.as_pointer(), x)).write(5);
            {
                let (__field, this) = (field_ptr!(__v.as_pointer(), in_), __v.as_pointer());
                {
                    (field_ptr!(__field.clone(), a)).write(field!(this, x).read());
                    {
                        let (__field, this) = (field_ptr!(__field.clone(), b), __field.clone());
                        (__field.clone()).write(field!(this, a).read() + 1);
                    }
                };
            }
            {
                let (__field, this) = (field_ptr!(__v.as_pointer(), in2), __v.as_pointer());
                {
                    (field_ptr!(__field.clone(), a)).write(field!(field!(this, in_), b).read());
                    {
                        let (__field, this) = (field_ptr!(__field.clone(), b), __field.clone());
                        (__field.clone()).write(field!(this, a).read() + 1);
                    }
                };
            }
            {
                let (__field, this) = (field_ptr!(__v.as_pointer(), s), __v.as_pointer());
                (__field.clone()).write(
                    field!(field!(this, in_), b).read() + field!(field!(this, in2), b).read(),
                );
            }
        };
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct M {
    #[offset(0)]
    pub z: i32,
}
impl M {
    pub fn mk(this: LvalueRef<Self>) -> Out {
        let this = this.as_pointer();
        return {
            let __v: Value<Out> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                (field_ptr!(__v.as_pointer(), x)).write(field!(this, z).read());
                {
                    let (__field, this) = (field_ptr!(__v.as_pointer(), in_), __v.as_pointer());
                    {
                        (field_ptr!(__field.clone(), a)).write(field!(this, x).read());
                        {
                            let (__field, this) = (field_ptr!(__field.clone(), b), __field.clone());
                            (__field.clone()).write(field!(this, a).read() + 1);
                        }
                    };
                }
                {
                    let (__field, this) = (field_ptr!(__v.as_pointer(), in2), __v.as_pointer());
                    {
                        (field_ptr!(__field.clone(), a)).write(field!(field!(this, in_), b).read());
                        {
                            let (__field, this) = (field_ptr!(__field.clone(), b), __field.clone());
                            (__field.clone()).write(field!(this, a).read() + 1);
                        }
                    };
                }
                {
                    let (__field, this) = (field_ptr!(__v.as_pointer(), s), __v.as_pointer());
                    (__field.clone()).write(
                        field!(field!(this, in_), b).read() + field!(field!(this, in2), b).read(),
                    );
                }
            };
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for M {
    fn default() -> Self {
        { M { z: 3 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(p, P, |p| {
        (field_ptr!(p.clone(), w)).write(2);
        (field_ptr!(p.clone(), h)).write(3);
        {
            let (__field, this) = (field_ptr!(p.clone(), area), p.clone());
            (__field.clone()).write(field!(this, w).read() * field!(this, h).read());
        }
        {
            let (__field, this) = (field_ptr!(p.clone(), label), p.clone());
            (__field.clone()).write({ temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = (Ptr::<i8 >::from_string_literal(b"p" ) ).to_c_bytes(); __s.extend_from_slice( &(*temporary!(__tmp_3 = Rc::new(RefCell::new(i32::format_into( field!(this , area).read()  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref())  ); __s} } ) ;
        }
        {
            let (__field, this) = (field_ptr!(p.clone(), self_), p.clone());
            (__field.clone()).write((this).clone());
        }
        {
            let (__field, this) = (field_ptr!(p.clone(), t), p.clone());
            (__field.clone()).write({ P::twice(LvalueRef::bind(this.clone())) });
        }
    });
    printf!(
        b"%d %s %d %d\n",
        { (*p.borrow()).area },
        field_ref!(p.as_pointer(), label).decay(),
        ({ { (*p.borrow()).self_.clone() } } == { p.as_pointer() }) as i32,
        { (*p.borrow()).t }
    );
    object!(q, P, |q| ({ make_2(q.clone(), 4,) }));
    printf!(
        b"%d %s %d\n",
        { (*q.borrow()).area },
        field_ref!(q.as_pointer(), label).decay(),
        { (*q.borrow()).t }
    );
    object!(o, Out, |o| {
        (field_ptr!(o.clone(), x)).write(1);
        {
            let (__field, this) = (field_ptr!(o.clone(), in_), o.clone());
            {
                (field_ptr!(__field.clone(), a)).write(field!(this, x).read());
                {
                    let (__field, this) = (field_ptr!(__field.clone(), b), __field.clone());
                    (__field.clone()).write(field!(this, a).read() + 1);
                }
            };
        }
        {
            let (__field, this) = (field_ptr!(o.clone(), in2), o.clone());
            {
                (field_ptr!(__field.clone(), a)).write(field!(field!(this, in_), b).read());
                {
                    let (__field, this) = (field_ptr!(__field.clone(), b), __field.clone());
                    (__field.clone()).write(field!(this, a).read() + 1);
                }
            };
        }
        {
            let (__field, this) = (field_ptr!(o.clone(), s), o.clone());
            (__field.clone())
                .write(field!(field!(this, in_), b).read() + field!(field!(this, in2), b).read());
        }
    });
    printf!(
        b"%d %d %d %d\n",
        { (*o.borrow()).in_.b },
        { (*o.borrow()).in2.a },
        { (*o.borrow()).in2.b },
        { (*o.borrow()).s }
    );
    object!(h, H::constructor_1(5));
    printf!(b"%d %d %d\n", { (*h.borrow()).n }, { (*h.borrow()).o.x }, {
        (*h.borrow()).o.s
    });
    {
        temporary!(__tmp_4: Value<Out > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<Out > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            {
                temporary!(__tmp_4, {
                    (field_ptr!(__tmp_4.as_pointer(), x)).write(7);
                    {
                        let (__field, this) =
                            (field_ptr!(__tmp_4.as_pointer(), in_), __tmp_4.as_pointer());
                        {
                            (field_ptr!(__field.clone(), a)).write(field!(this, x).read());
                            {
                                let (__field, this) =
                                    (field_ptr!(__field.clone(), b), __field.clone());
                                (__field.clone()).write(field!(this, a).read() + 1);
                            }
                        };
                    }
                    {
                        let (__field, this) =
                            (field_ptr!(__tmp_4.as_pointer(), in2), __tmp_4.as_pointer());
                        {
                            (field_ptr!(__field.clone(), a))
                                .write(field!(field!(this, in_), b).read());
                            {
                                let (__field, this) =
                                    (field_ptr!(__field.clone(), b), __field.clone());
                                (__field.clone()).write(field!(this, a).read() + 1);
                            }
                        };
                    }
                    {
                        let (__field, this) =
                            (field_ptr!(__tmp_4.as_pointer(), s), __tmp_4.as_pointer());
                        (__field.clone()).write(
                            field!(field!(this, in_), b).read()
                                + field!(field!(this, in2), b).read(),
                        );
                    }
                });
                sum_3(LvalueRef::bind(__tmp_4.as_pointer()))
            },
            {
                temporary!(__tmp_5, {
                    (field_ptr!(__tmp_5.as_pointer(), x)).write(8);
                    {
                        let (__field, this) =
                            (field_ptr!(__tmp_5.as_pointer(), in_), __tmp_5.as_pointer());
                        {
                            (field_ptr!(__field.clone(), a)).write(field!(this, x).read());
                            {
                                let (__field, this) =
                                    (field_ptr!(__field.clone(), b), __field.clone());
                                (__field.clone()).write(field!(this, a).read() + 1);
                            }
                        };
                    }
                    {
                        let (__field, this) =
                            (field_ptr!(__tmp_5.as_pointer(), in2), __tmp_5.as_pointer());
                        {
                            (field_ptr!(__field.clone(), a))
                                .write(field!(field!(this, in_), b).read());
                            {
                                let (__field, this) =
                                    (field_ptr!(__field.clone(), b), __field.clone());
                                (__field.clone()).write(field!(this, a).read() + 1);
                            }
                        };
                    }
                    (field_ptr!(__tmp_5.as_pointer(), s)).write(1);
                });
                sum_3(LvalueRef::bind(__tmp_5.as_pointer()))
            }
        )
    };
    object!(mut v, CxxVector<P>, |v| {
        temporary!(__tmp_6: Value<Box<[ P ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct( v , (((Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_6, { { (field_ptr!(__tmp_6.as_pointer().decay().offset(0), w)).write(1 ) ;
(field_ptr!(__tmp_6.as_pointer().decay().offset(0), h)).write(2 ) ;
{ let (__field, this) = (field_ptr!(__tmp_6.as_pointer().decay().offset(0), area), __tmp_6.as_pointer().decay().offset(0)); (__field.clone()).write(  field!(this , w).read() * field!(this , h).read()   ) ;
} { let (__field, this) = (field_ptr!(__tmp_6.as_pointer().decay().offset(0), label), __tmp_6.as_pointer().decay().offset(0)); (__field.clone()).write({ temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = (Ptr::<i8 >::from_string_literal(b"p" ) ).to_c_bytes(); __s.extend_from_slice( &(*temporary!(__tmp_7 = Rc::new(RefCell::new(i32::format_into( field!(this , area).read()  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref())  ); __s} } ) ;
} { let (__field, this) = (field_ptr!(__tmp_6.as_pointer().decay().offset(0), self_), __tmp_6.as_pointer().decay().offset(0)); (__field.clone()).write((this ).clone() ) ;
} { let (__field, this) = (field_ptr!(__tmp_6.as_pointer().decay().offset(0), t), __tmp_6.as_pointer().decay().offset(0)); (__field.clone()).write(  { P::twice ( LvalueRef::bind(this.clone()) , ) }   ) ;
} } ;
{ (field_ptr!(__tmp_6.as_pointer().decay().offset(1), w)).write(3 ) ;
(field_ptr!(__tmp_6.as_pointer().decay().offset(1), h)).write(4 ) ;
{ let (__field, this) = (field_ptr!(__tmp_6.as_pointer().decay().offset(1), area), __tmp_6.as_pointer().decay().offset(1)); (__field.clone()).write(  field!(this , w).read() * field!(this , h).read()   ) ;
} { let (__field, this) = (field_ptr!(__tmp_6.as_pointer().decay().offset(1), label), __tmp_6.as_pointer().decay().offset(1)); (__field.clone()).write({ temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = (Ptr::<i8 >::from_string_literal(b"p" ) ).to_c_bytes(); __s.extend_from_slice( &(*temporary!(__tmp_8 = Rc::new(RefCell::new(i32::format_into( field!(this , area).read()  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref())  ); __s} } ) ;
} { let (__field, this) = (field_ptr!(__tmp_6.as_pointer().decay().offset(1), self_), __tmp_6.as_pointer().decay().offset(1)); (__field.clone()).write((this ).clone() ) ;
} { let (__field, this) = (field_ptr!(__tmp_6.as_pointer().decay().offset(1), t), __tmp_6.as_pointer().decay().offset(1)); (__field.clone()).write(  { P::twice ( LvalueRef::bind(this.clone()) , ) }   ) ;
} } ;
} ).decay()  , 2) ))).as_pointer()).bind_parameter_object(),))
    });
    {
        temporary!(__tmp_9: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back( &mut v  , (temporary!(__tmp_9, { (field_ptr!(__tmp_9.as_pointer(), w)).write(5 ) ;
(field_ptr!(__tmp_9.as_pointer(), h)).write(6 ) ;
{ let (__field, this) = (field_ptr!(__tmp_9.as_pointer(), area), __tmp_9.as_pointer()); (__field.clone()).write(  field!(this , w).read() * field!(this , h).read()   ) ;
} { let (__field, this) = (field_ptr!(__tmp_9.as_pointer(), label), __tmp_9.as_pointer()); (__field.clone()).write({ temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = (Ptr::<i8 >::from_string_literal(b"p" ) ).to_c_bytes(); __s.extend_from_slice( &(*temporary!(__tmp_10 = Rc::new(RefCell::new(i32::format_into( field!(this , area).read()  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref())  ); __s} } ) ;
} { let (__field, this) = (field_ptr!(__tmp_9.as_pointer(), self_), __tmp_9.as_pointer()); (__field.clone()).write((this ).clone() ) ;
} { let (__field, this) = (field_ptr!(__tmp_9.as_pointer(), t), __tmp_9.as_pointer()); (__field.clone()).write(  { P::twice ( LvalueRef::bind(this.clone()) , ) }   ) ;
} } )).bind_rvalue())
    };
    {
        let __begin1: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e: Ptr<P> = (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                .as_pointer();
            printf!(b"%s ", field_ref!(e, label).decay());
        }
    }
    object!(l, L, |l| {
        (field_ptr!(l.clone(), k)).write(4);
        (field_ptr!(l.clone(), f)).write(FnPtr::<fn(i32) -> i32>::new(|mut q: i32| -> i32 {
            {
                return q;
            }
        }));
        {
            let (__field, this) = (field_ptr!(l.clone(), r), l.clone());
            (__field.clone()).write({
                ({
                    (lambda!(
                        {
                            let this_: Value<Ptr<L>> = Rc::new(RefCell::new((this).clone()));
                        },
                        || -> i32 {
                            return field!(*this_.borrow(), k).read() + 1;
                        }
                    ))
                    .clone()
                })
                .call()
            });
        }
    });
    printf!(b"%d %d\n", { (*l.borrow()).r }, {
        { (*l.borrow()).f.clone() }.call(2)
    });
    {
        temporary!(__tmp_11: Value<M > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%d %d\n", { g_4.with(|rc| *rc.borrow()).s }, {
            ({
                M::mk(LvalueRef::bind(temporary!(
                    __tmp_11 = Rc::new(RefCell::new(M { z: 3 }))
                )))
            })
            .s
        })
    };
    let arr: Value<Box<[In]>> = Rc::new(RefCell::new(
        (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        {
            (field_ptr!(arr.as_pointer().decay().offset(0), a)).write(1);
            {
                let (__field, this) = (
                    field_ptr!(arr.as_pointer().decay().offset(0), b),
                    arr.as_pointer().decay().offset(0),
                );
                (__field.clone()).write(field!(this, a).read() + 1);
            }
        };
        (arr.as_pointer().decay().offset(1)).write(In { a: 2, b: 9 });
        for __tmp_12 in 2..3 {
            {
                (field_ptr!(arr.as_pointer().decay().offset(__tmp_12), a)).write(0_i32);
                {
                    let (__field, this) = (
                        field_ptr!(arr.as_pointer().decay().offset(__tmp_12), b),
                        arr.as_pointer().decay().offset(__tmp_12),
                    );
                    (__field.clone()).write(field!(this, a).read() + 1);
                }
            };
        }
    };
    printf!(
        b"%d %d %d\n",
        { (*arr.borrow())[(0) as usize].b },
        { (*arr.borrow())[(1) as usize].b },
        { (*arr.borrow())[(2) as usize].b }
    );
    let mut np: Ptr<P> = {
        let __p = Ptr::alloc(<P as ZeroInitialization>::zero_init());
        {
            (field_ptr!(__p.clone(), w)).write(7);
            (field_ptr!(__p.clone(), h)).write(8);
            {
                let (__field, this) = (field_ptr!(__p.clone(), area), __p.clone());
                (__field.clone()).write(field!(this, w).read() * field!(this, h).read());
            }
            {
                let (__field, this) = (field_ptr!(__p.clone(), label), __p.clone());
                (__field.clone()).write({ temporary!(__tmp_13: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = (Ptr::<i8 >::from_string_literal(b"p" ) ).to_c_bytes(); __s.extend_from_slice( &(*temporary!(__tmp_13 = Rc::new(RefCell::new(i32::format_into( field!(this , area).read()  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref())  ); __s} } ) ;
            }
            {
                let (__field, this) = (field_ptr!(__p.clone(), self_), __p.clone());
                (__field.clone()).write((this).clone());
            }
            {
                let (__field, this) = (field_ptr!(__p.clone(), t), __p.clone());
                (__field.clone()).write({ P::twice(LvalueRef::bind(this.clone())) });
            }
        };
        __p
    };
    printf!(
        b"%d %d\n",
        field!(np, area).read(),
        ({ field!(np, self_).cloned() } == { (np).clone() }) as i32
    );
    {
        let __p = (np).clone();
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    object!(i, In::constructor_1());
    (*i.borrow_mut()) = {
        let __v: Value<In> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            (field_ptr!(__v.as_pointer(), a)).write(41);
            {
                let (__field, this) = (field_ptr!(__v.as_pointer(), b), __v.as_pointer());
                (__field.clone()).write(field!(this, a).read() + 1);
            }
        };
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    printf!(b"%d\n", { (*i.borrow()).b });
    return 0;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        P::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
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
    let _ = g_4.with(|_| ());
}
