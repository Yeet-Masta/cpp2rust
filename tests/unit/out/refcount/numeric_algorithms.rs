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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_plus_void_ {}
impl std_plus_void_ {
    pub fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        a: LvalueRef<Vec<i8>>,
        b: LvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write({
            let mut __s = ({ (*a.upgrade().deref()).clone() });
            __s.append_chars((*b.upgrade().deref()).chars());
            __s
        });
        return;
    }
    pub fn operator_call_1__Bool__Bool(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<bool>,
        b: RvalueRef<bool>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ ((a.read()) as i32) } + { ((b.read()) as i32) });
    }
    pub fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ (a.read()) } + { (b.read()) });
    }
    pub fn operator_call_1_int_ref__Bool(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: RvalueRef<bool>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ (a.read()) } + { ((b.read()) as i32) });
    }
    pub fn operator_call_1_class_std_basic_string_char__class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        a: RvalueRef<Vec<i8>>,
        b: RvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write({
            let mut __s = (a.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            __s.append_chars((*b.upgrade().deref()).chars());
            __s
        });
        return;
    }
    pub fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        a: LvalueRef<Vec<i8>>,
        b: RvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write({
            let mut __s = ({ (*a.upgrade().deref()).clone() });
            __s.append_chars((*b.upgrade().deref()).chars());
            __s
        });
        return;
    }
    pub fn operator_call_1_int_int(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<i32>,
        b: RvalueRef<i32>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ (a.read()) } + { (b.read()) });
    }
    pub fn operator_call_1_int_ref_int(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: RvalueRef<i32>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ (a.read()) } + { (b.read()) });
    }
    pub fn operator_call_1_class_std_basic_string_char__class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        a: RvalueRef<Vec<i8>>,
        b: LvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write({
            let mut __s = (a.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            __s.append_chars((*b.upgrade().deref()).chars());
            __s
        });
        return;
    }
    pub fn operator_call_1_int__Bool(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<i32>,
        b: RvalueRef<bool>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ (a.read()) } + { ((b.read()) as i32) });
    }
    pub fn operator_call_1_int_int_ref(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ (a.read()) } + { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_void_ {}
impl std_equal_to_void_ {
    pub fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Vec<i8>>,
        b: LvalueRef<Vec<i8>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return (&(*a.upgrade().deref())) == (&(*b.upgrade().deref()));
    }
    pub fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ (a.read()) } == { (b.read()) });
    }
}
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
pub fn P_0(x: LvalueRef<Const<Vec<i8>>>) {
    let x = x.const_cast();
    {
        {
            libcc2rs::cout()
                .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*x.upgrade().deref())))));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
        }
    };
}
pub fn P_1(x: LvalueRef<Const<i32>>) {
    let x = x.const_cast();
    {
        {
            let mut __tmp_0 = { (x.read()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_0)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
        }
    };
}
pub fn show_2(c: LvalueRef<Const<CxxVector<Vec<i8>>>>) {
    let c = c.const_cast();
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('[' as i8)));
    };
    {
        let __begin0: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*c.upgrade().deref()).begin()));
        let __end0: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*c.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<Vec<i8>> =
                (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .const_cast();
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*x.upgrade().deref()))))
                    });
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
        }
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"]\n")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
}
pub fn show_3(c: LvalueRef<Const<CxxVector<i32>>>) {
    let c = c.const_cast();
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('[' as i8)));
    };
    {
        let __begin0: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*c.upgrade().deref()).begin()));
        let __end0: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*c.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<i32> =
                (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .const_cast();
            {
                {
                    let mut __tmp_1 = { (x.read()) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_1)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
        }
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"]\n")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
}
pub fn run_4(values: LvalueRef<Const<CxxVector<Vec<i8>>>>, last: LvalueRef<Const<Vec<i8>>>) {
    let values = values.const_cast();
    let last = last.const_cast();
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_3: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_4: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_2,
                    ({
                        temporary!(__tmp_3 = Rc::new(RefCell::new((*v.borrow()).begin())));
                        temporary!(__tmp_4 = Rc::new(RefCell::new((*v.borrow()).end())));
                        reduce_5(
                            __tmp_2.as_pointer(),
                            ParameterObject::bind(__tmp_3.as_pointer()),
                            ParameterObject::bind(__tmp_4.as_pointer()),
                        )
                    })
                );
                P_0(LvalueRef::bind(__tmp_2.as_pointer()))
            })
        };
        ({ show_2(LvalueRef::bind(v.as_pointer())) });
        ({ show_2(LvalueRef::bind(o.as_pointer())) });
        ({ show_2(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_6: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_7: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_5,
                    ({
                        temporary!(__tmp_6 = Rc::new(RefCell::new((*v.borrow()).begin())));
                        temporary!(__tmp_7 = Rc::new(RefCell::new((*v.borrow()).end())));
                        temporary!(
                            __tmp_8 = Rc::new(RefCell::new((*last.upgrade().deref()).clone()))
                        );
                        reduce_6(
                            __tmp_5.as_pointer(),
                            ParameterObject::bind(__tmp_6.as_pointer()),
                            ParameterObject::bind(__tmp_7.as_pointer()),
                            ParameterObject::bind(__tmp_8.as_pointer()),
                            <std_plus_void_>::default(),
                        )
                    })
                );
                P_0(LvalueRef::bind(__tmp_5.as_pointer()))
            })
        };
        ({ show_2(LvalueRef::bind(v.as_pointer())) });
        ({ show_2(LvalueRef::bind(o.as_pointer())) });
        ({ show_2(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_10: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_11: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_12: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_9 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_10 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            temporary!(__tmp_11 = Rc::new(RefCell::new((*v.borrow()).end())));
                            temporary!(__tmp_12 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            transform_reduce_7(
                                ParameterObject::bind(__tmp_10.as_pointer()),
                                ParameterObject::bind(__tmp_11.as_pointer()),
                                ParameterObject::bind(__tmp_12.as_pointer()),
                                0,
                                <std_plus_void_>::default(),
                                <std_equal_to_void_>::default(),
                            )
                        })
                    ))
                );
                P_1(LvalueRef::bind(__tmp_9.as_pointer()))
            })
        };
        ({ show_2(LvalueRef::bind(v.as_pointer())) });
        ({ show_2(LvalueRef::bind(o.as_pointer())) });
        ({ show_2(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_14: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_15: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_16: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_13: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_13,
                    ({
                        temporary!(__tmp_14 = Rc::new(RefCell::new((*v.borrow()).begin())));
                        temporary!(__tmp_15 = Rc::new(RefCell::new((*v.borrow()).end())));
                        temporary!(
                            __tmp_16 = Rc::new(RefCell::new((*last.upgrade().deref()).clone()))
                        );
                        transform_reduce_8(
                            __tmp_13.as_pointer(),
                            ParameterObject::bind(__tmp_14.as_pointer()),
                            ParameterObject::bind(__tmp_15.as_pointer()),
                            ParameterObject::bind(__tmp_16.as_pointer()),
                            <std_plus_void_>::default(),
                            {
                                FnPtr::<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>::new(
                                    |__return: Ptr<Vec<i8>>, x: LvalueRef<Const<Vec<i8>>>| {
                                        let x = x.const_cast();
                                        __return.write({
                                            let mut __s = ({ (*x.upgrade().deref()).clone() });
                                            __s.append_chars((*x.upgrade().deref()).chars());
                                            __s
                                        });
                                        return;
                                    },
                                )
                            },
                        )
                    })
                );
                P_0(LvalueRef::bind(__tmp_13.as_pointer()))
            })
        };
        ({ show_2(LvalueRef::bind(v.as_pointer())) });
        ({ show_2(LvalueRef::bind(o.as_pointer())) });
        ({ show_2(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_17: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_18: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_19: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<Vec<i8>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_17 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_18 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_19 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    inclusive_scan_9(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_17.as_pointer()),
                        ParameterObject::bind(__tmp_18.as_pointer()),
                        ParameterObject::bind(__tmp_19.as_pointer()),
                    )
                });
            }
        };
        ({ show_2(LvalueRef::bind(v.as_pointer())) });
        ({ show_2(LvalueRef::bind(o.as_pointer())) });
        ({ show_2(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_20: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_21: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_22: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<Vec<i8>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_20 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_21 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_22 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    inclusive_scan_10(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_20.as_pointer()),
                        ParameterObject::bind(__tmp_21.as_pointer()),
                        ParameterObject::bind(__tmp_22.as_pointer()),
                        <std_plus_void_>::default(),
                    )
                });
            }
        };
        ({ show_2(LvalueRef::bind(v.as_pointer())) });
        ({ show_2(LvalueRef::bind(o.as_pointer())) });
        ({ show_2(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_23: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_24: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_25: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_26: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<Vec<i8>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_23 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_24 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_25 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    temporary!(__tmp_26 = Rc::new(RefCell::new((*last.upgrade().deref()).clone())));
                    inclusive_scan_11(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_23.as_pointer()),
                        ParameterObject::bind(__tmp_24.as_pointer()),
                        ParameterObject::bind(__tmp_25.as_pointer()),
                        <std_plus_void_>::default(),
                        ParameterObject::bind(__tmp_26.as_pointer()),
                    )
                });
            }
        };
        ({ show_2(LvalueRef::bind(v.as_pointer())) });
        ({ show_2(LvalueRef::bind(o.as_pointer())) });
        ({ show_2(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_27: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_28: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_29: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<Vec<i8>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_27 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_28 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_29 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    temporary!(__tmp_30 = Rc::new(RefCell::new((*last.upgrade().deref()).clone())));
                    exclusive_scan_12(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_27.as_pointer()),
                        ParameterObject::bind(__tmp_28.as_pointer()),
                        ParameterObject::bind(__tmp_29.as_pointer()),
                        ParameterObject::bind(__tmp_30.as_pointer()),
                    )
                });
            }
        };
        ({ show_2(LvalueRef::bind(v.as_pointer())) });
        ({ show_2(LvalueRef::bind(o.as_pointer())) });
        ({ show_2(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_31: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_32: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_33: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_34: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<Vec<i8>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_31 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_32 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_33 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    temporary!(__tmp_34 = Rc::new(RefCell::new((*last.upgrade().deref()).clone())));
                    exclusive_scan_13(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_31.as_pointer()),
                        ParameterObject::bind(__tmp_32.as_pointer()),
                        ParameterObject::bind(__tmp_33.as_pointer()),
                        ParameterObject::bind(__tmp_34.as_pointer()),
                        <std_plus_void_>::default(),
                    )
                });
            }
        };
        ({ show_2(LvalueRef::bind(v.as_pointer())) });
        ({ show_2(LvalueRef::bind(o.as_pointer())) });
        ({ show_2(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_35: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_36: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_37: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<Vec<i8>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_35 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_36 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_37 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    transform_inclusive_scan_14(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_35.as_pointer()),
                        ParameterObject::bind(__tmp_36.as_pointer()),
                        ParameterObject::bind(__tmp_37.as_pointer()),
                        <std_plus_void_>::default(),
                        {
                            FnPtr::<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>::new(
                                |__return: Ptr<Vec<i8>>, x: LvalueRef<Const<Vec<i8>>>| {
                                    let x = x.const_cast();
                                    __return.write({
                                        let mut __s = ({ (*x.upgrade().deref()).clone() });
                                        __s.append_chars((*x.upgrade().deref()).chars());
                                        __s
                                    });
                                    return;
                                },
                            )
                        },
                    )
                });
            }
        };
        ({ show_2(LvalueRef::bind(v.as_pointer())) });
        ({ show_2(LvalueRef::bind(o.as_pointer())) });
        ({ show_2(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_38: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_39: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_40: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_41: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<Vec<i8>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_38 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_39 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_40 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    temporary!(__tmp_41 = Rc::new(RefCell::new((*last.upgrade().deref()).clone())));
                    transform_inclusive_scan_15(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_38.as_pointer()),
                        ParameterObject::bind(__tmp_39.as_pointer()),
                        ParameterObject::bind(__tmp_40.as_pointer()),
                        <std_plus_void_>::default(),
                        {
                            FnPtr::<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>::new(
                                |__return: Ptr<Vec<i8>>, x: LvalueRef<Const<Vec<i8>>>| {
                                    let x = x.const_cast();
                                    __return.write({
                                        let mut __s = ({ (*x.upgrade().deref()).clone() });
                                        __s.append_chars((*x.upgrade().deref()).chars());
                                        __s
                                    });
                                    return;
                                },
                            )
                        },
                        ParameterObject::bind(__tmp_41.as_pointer()),
                    )
                });
            }
        };
        ({ show_2(LvalueRef::bind(v.as_pointer())) });
        ({ show_2(LvalueRef::bind(o.as_pointer())) });
        ({ show_2(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_42: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_43: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_44: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_45: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<Vec<i8>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_42 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_43 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_44 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    temporary!(__tmp_45 = Rc::new(RefCell::new((*last.upgrade().deref()).clone())));
                    transform_exclusive_scan_16(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_42.as_pointer()),
                        ParameterObject::bind(__tmp_43.as_pointer()),
                        ParameterObject::bind(__tmp_44.as_pointer()),
                        ParameterObject::bind(__tmp_45.as_pointer()),
                        <std_plus_void_>::default(),
                        {
                            FnPtr::<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>::new(
                                |__return: Ptr<Vec<i8>>, x: LvalueRef<Const<Vec<i8>>>| {
                                    let x = x.const_cast();
                                    __return.write({
                                        let mut __s = ({ (*x.upgrade().deref()).clone() });
                                        __s.append_chars((*x.upgrade().deref()).chars());
                                        __s
                                    });
                                    return;
                                },
                            )
                        },
                    )
                });
            }
        };
        ({ show_2(LvalueRef::bind(v.as_pointer())) });
        ({ show_2(LvalueRef::bind(o.as_pointer())) });
        ({ show_2(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_46: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_47: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_48: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<Vec<i8>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_46 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_47 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_48 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    partial_sum_17(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_46.as_pointer()),
                        ParameterObject::bind(__tmp_47.as_pointer()),
                        ParameterObject::bind(__tmp_48.as_pointer()),
                    )
                });
            }
        };
        ({ show_2(LvalueRef::bind(v.as_pointer())) });
        ({ show_2(LvalueRef::bind(o.as_pointer())) });
        ({ show_2(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_49: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_50: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_51: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<Vec<i8>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_49 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_50 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_51 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    partial_sum_18(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_49.as_pointer()),
                        ParameterObject::bind(__tmp_50.as_pointer()),
                        ParameterObject::bind(__tmp_51.as_pointer()),
                        {
                            FnPtr::<
                                fn(
                                    Ptr<Vec<i8>>,
                                    LvalueRef<Const<Vec<i8>>>,
                                    LvalueRef<Const<Vec<i8>>>,
                                ),
                            >::new(
                                |__return: Ptr<Vec<i8>>,
                                 a: LvalueRef<Const<Vec<i8>>>,
                                 b: LvalueRef<Const<Vec<i8>>>| {
                                    {
                                        let a = a.const_cast();
                                        let b = b.const_cast();
                                        __return.write({
                                            let mut __s = ({ (*b.upgrade().deref()).clone() });
                                            __s.append_chars((*a.upgrade().deref()).chars());
                                            __s
                                        });
                                        return;
                                    }
                                },
                            )
                        },
                    )
                });
            }
        };
        ({ show_2(LvalueRef::bind(v.as_pointer())) });
        ({ show_2(LvalueRef::bind(o.as_pointer())) });
        ({ show_2(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_52: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_53: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_54: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<Vec<i8>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_52 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_53 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_54 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    adjacent_difference_19(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_52.as_pointer()),
                        ParameterObject::bind(__tmp_53.as_pointer()),
                        ParameterObject::bind(__tmp_54.as_pointer()),
                        <std_plus_void_>::default(),
                    )
                });
            }
        };
        ({ show_2(LvalueRef::bind(v.as_pointer())) });
        ({ show_2(LvalueRef::bind(o.as_pointer())) });
        ({ show_2(LvalueRef::bind(w.as_pointer())) });
    }
}
pub fn run_20(values: LvalueRef<Const<CxxVector<i32>>>, last: LvalueRef<Const<i32>>) {
    let values = values.const_cast();
    let last = last.const_cast();
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_56: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_57: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_55: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_55 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_56 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            temporary!(__tmp_57 = Rc::new(RefCell::new((*v.borrow()).end())));
                            reduce_21(
                                ParameterObject::bind(__tmp_56.as_pointer()),
                                ParameterObject::bind(__tmp_57.as_pointer()),
                            )
                        })
                    ))
                );
                P_1(LvalueRef::bind(__tmp_55.as_pointer()))
            })
        };
        ({ show_3(LvalueRef::bind(v.as_pointer())) });
        ({ show_3(LvalueRef::bind(o.as_pointer())) });
        ({ show_3(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_59: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_60: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_58: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_58 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_59 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            temporary!(__tmp_60 = Rc::new(RefCell::new((*v.borrow()).end())));
                            reduce_22(
                                ParameterObject::bind(__tmp_59.as_pointer()),
                                ParameterObject::bind(__tmp_60.as_pointer()),
                                (last.read()),
                                <std_plus_void_>::default(),
                            )
                        })
                    ))
                );
                P_1(LvalueRef::bind(__tmp_58.as_pointer()))
            })
        };
        ({ show_3(LvalueRef::bind(v.as_pointer())) });
        ({ show_3(LvalueRef::bind(o.as_pointer())) });
        ({ show_3(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_62: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_63: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_64: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_61: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_61 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_62 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            temporary!(__tmp_63 = Rc::new(RefCell::new((*v.borrow()).end())));
                            temporary!(__tmp_64 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            transform_reduce_23(
                                ParameterObject::bind(__tmp_62.as_pointer()),
                                ParameterObject::bind(__tmp_63.as_pointer()),
                                ParameterObject::bind(__tmp_64.as_pointer()),
                                0,
                                <std_plus_void_>::default(),
                                <std_equal_to_void_>::default(),
                            )
                        })
                    ))
                );
                P_1(LvalueRef::bind(__tmp_61.as_pointer()))
            })
        };
        ({ show_3(LvalueRef::bind(v.as_pointer())) });
        ({ show_3(LvalueRef::bind(o.as_pointer())) });
        ({ show_3(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_66: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_67: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_65: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_65 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_66 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            temporary!(__tmp_67 = Rc::new(RefCell::new((*v.borrow()).end())));
                            transform_reduce_24(
                                ParameterObject::bind(__tmp_66.as_pointer()),
                                ParameterObject::bind(__tmp_67.as_pointer()),
                                (last.read()),
                                <std_plus_void_>::default(),
                                FnPtr::<fn(LvalueRef<Const<i32>>) -> i32>::new(
                                    |x: LvalueRef<Const<i32>>| -> i32 {
                                        {
                                            let x = x.const_cast();
                                            return ((x.read()) + (x.read()));
                                        }
                                    },
                                ),
                            )
                        })
                    ))
                );
                P_1(LvalueRef::bind(__tmp_65.as_pointer()))
            })
        };
        ({ show_3(LvalueRef::bind(v.as_pointer())) });
        ({ show_3(LvalueRef::bind(o.as_pointer())) });
        ({ show_3(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_68: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_69: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_70: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_68 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_69 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_70 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    inclusive_scan_25(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_68.as_pointer()),
                        ParameterObject::bind(__tmp_69.as_pointer()),
                        ParameterObject::bind(__tmp_70.as_pointer()),
                    )
                });
            }
        };
        ({ show_3(LvalueRef::bind(v.as_pointer())) });
        ({ show_3(LvalueRef::bind(o.as_pointer())) });
        ({ show_3(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_71: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_72: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_73: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_71 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_72 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_73 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    inclusive_scan_26(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_71.as_pointer()),
                        ParameterObject::bind(__tmp_72.as_pointer()),
                        ParameterObject::bind(__tmp_73.as_pointer()),
                        <std_plus_void_>::default(),
                    )
                });
            }
        };
        ({ show_3(LvalueRef::bind(v.as_pointer())) });
        ({ show_3(LvalueRef::bind(o.as_pointer())) });
        ({ show_3(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_74: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_75: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_76: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_74 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_75 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_76 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    inclusive_scan_27(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_74.as_pointer()),
                        ParameterObject::bind(__tmp_75.as_pointer()),
                        ParameterObject::bind(__tmp_76.as_pointer()),
                        <std_plus_void_>::default(),
                        (last.read()),
                    )
                });
            }
        };
        ({ show_3(LvalueRef::bind(v.as_pointer())) });
        ({ show_3(LvalueRef::bind(o.as_pointer())) });
        ({ show_3(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_77: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_78: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_79: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_77 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_78 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_79 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    exclusive_scan_28(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_77.as_pointer()),
                        ParameterObject::bind(__tmp_78.as_pointer()),
                        ParameterObject::bind(__tmp_79.as_pointer()),
                        (last.read()),
                    )
                });
            }
        };
        ({ show_3(LvalueRef::bind(v.as_pointer())) });
        ({ show_3(LvalueRef::bind(o.as_pointer())) });
        ({ show_3(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_80: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_81: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_82: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_80 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_81 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_82 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    exclusive_scan_29(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_80.as_pointer()),
                        ParameterObject::bind(__tmp_81.as_pointer()),
                        ParameterObject::bind(__tmp_82.as_pointer()),
                        (last.read()),
                        <std_plus_void_>::default(),
                    )
                });
            }
        };
        ({ show_3(LvalueRef::bind(v.as_pointer())) });
        ({ show_3(LvalueRef::bind(o.as_pointer())) });
        ({ show_3(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_83: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_84: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_85: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_83 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_84 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_85 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    transform_inclusive_scan_30(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_83.as_pointer()),
                        ParameterObject::bind(__tmp_84.as_pointer()),
                        ParameterObject::bind(__tmp_85.as_pointer()),
                        <std_plus_void_>::default(),
                        FnPtr::<fn(LvalueRef<Const<i32>>) -> i32>::new(
                            |x: LvalueRef<Const<i32>>| -> i32 {
                                {
                                    let x = x.const_cast();
                                    return ((x.read()) + (x.read()));
                                }
                            },
                        ),
                    )
                });
            }
        };
        ({ show_3(LvalueRef::bind(v.as_pointer())) });
        ({ show_3(LvalueRef::bind(o.as_pointer())) });
        ({ show_3(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_86: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_87: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_88: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_86 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_87 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_88 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    transform_inclusive_scan_31(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_86.as_pointer()),
                        ParameterObject::bind(__tmp_87.as_pointer()),
                        ParameterObject::bind(__tmp_88.as_pointer()),
                        <std_plus_void_>::default(),
                        FnPtr::<fn(LvalueRef<Const<i32>>) -> i32>::new(
                            |x: LvalueRef<Const<i32>>| -> i32 {
                                {
                                    let x = x.const_cast();
                                    return ((x.read()) + (x.read()));
                                }
                            },
                        ),
                        (last.read()),
                    )
                });
            }
        };
        ({ show_3(LvalueRef::bind(v.as_pointer())) });
        ({ show_3(LvalueRef::bind(o.as_pointer())) });
        ({ show_3(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_89: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_90: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_91: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_89 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_90 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_91 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    transform_exclusive_scan_32(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_89.as_pointer()),
                        ParameterObject::bind(__tmp_90.as_pointer()),
                        ParameterObject::bind(__tmp_91.as_pointer()),
                        (last.read()),
                        <std_plus_void_>::default(),
                        FnPtr::<fn(LvalueRef<Const<i32>>) -> i32>::new(
                            |x: LvalueRef<Const<i32>>| -> i32 {
                                {
                                    let x = x.const_cast();
                                    return ((x.read()) + (x.read()));
                                }
                            },
                        ),
                    )
                });
            }
        };
        ({ show_3(LvalueRef::bind(v.as_pointer())) });
        ({ show_3(LvalueRef::bind(o.as_pointer())) });
        ({ show_3(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_92: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_93: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_94: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_92 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_93 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_94 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    partial_sum_33(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_92.as_pointer()),
                        ParameterObject::bind(__tmp_93.as_pointer()),
                        ParameterObject::bind(__tmp_94.as_pointer()),
                    )
                });
            }
        };
        ({ show_3(LvalueRef::bind(v.as_pointer())) });
        ({ show_3(LvalueRef::bind(o.as_pointer())) });
        ({ show_3(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_95: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_96: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_97: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_95 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_96 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_97 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    partial_sum_34(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_95.as_pointer()),
                        ParameterObject::bind(__tmp_96.as_pointer()),
                        ParameterObject::bind(__tmp_97.as_pointer()),
                        FnPtr::<fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> i32>::new(
                            |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> i32 {
                                {
                                    let a = a.const_cast();
                                    let b = b.const_cast();
                                    return ({ (b.read()) } + { (a.read()) });
                                }
                            },
                        ),
                    )
                });
            }
        };
        ({ show_3(LvalueRef::bind(v.as_pointer())) });
        ({ show_3(LvalueRef::bind(o.as_pointer())) });
        ({ show_3(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_98: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_99: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_100: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_98 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_99 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_100 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    adjacent_difference_35(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_98.as_pointer()),
                        ParameterObject::bind(__tmp_99.as_pointer()),
                        ParameterObject::bind(__tmp_100.as_pointer()),
                        <std_plus_void_>::default(),
                    )
                });
            }
        };
        ({ show_3(LvalueRef::bind(v.as_pointer())) });
        ({ show_3(LvalueRef::bind(o.as_pointer())) });
        ({ show_3(LvalueRef::bind(w.as_pointer())) });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_102: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..6).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_101: Value<CxxVector<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_103: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_101,
                CxxVector::construct(
                    (__tmp_101.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_102 = Rc::new(RefCell::new(Box::<[_]>::from([
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"d")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"e")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                            ])))
                        )
                        .decay()),
                        6
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            temporary!(
                __tmp_103 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            run_4(
                LvalueRef::bind(__tmp_101.as_pointer()),
                LvalueRef::bind(__tmp_103.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_104: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_105: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_104,
                CxxVector::construct(
                    (__tmp_104.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        ((Rc::new(RefCell::new(Box::<[_]>::from([4, 2, 2, 1, 5, 3,])))).decay()),
                        6
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            temporary!(__tmp_105 = Rc::new(RefCell::new(9)));
            run_20(
                LvalueRef::bind(__tmp_104.as_pointer()),
                LvalueRef::bind(__tmp_105.as_pointer()),
            )
        })
    };
    0
}
pub fn reduce_5(
    __return: Ptr<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let sum: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_sum = DestroyGuard::new(&sum);
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_106: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    (*sum.borrow_mut()) = (temporary!(
                        __tmp_106 = Rc::new(RefCell::new({
                            let mut __s = ({ (*sum.borrow_mut()).take_chars() });
                            __s.append_chars(
                                (*(Indirection::indirection(
                                    ((first).clone()).bind_lvalue_const(),
                                ))
                                .as_pointer()
                                .upgrade()
                                .deref())
                                .chars(),
                            );
                            __s
                        }))
                    ))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
                }
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write((*sum.borrow_mut()).take_chars());
    return;
}
pub fn reduce_21(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> i32 {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut sum: i32 = 0_i32;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            sum = (sum
                + ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()));
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return sum;
}
pub fn reduce_6(
    __return: Ptr<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    init: ParameterObject<Vec<i8>>,
    op: std_plus_void_,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let init = init.as_pointer();
    let op: Value<std_plus_void_> = Rc::new(RefCell::new(op));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_107: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    init .write( (temporary!(__tmp_107, std_plus_void_ :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char__ref ( LvalueRef::bind(op .as_pointer() ) , __tmp_107.as_pointer() , RvalueRef ::bind ( (init ).clone() ) , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , ) ) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
                }
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write(init.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    return;
}
pub fn reduce_22(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    init: i32,
    op: std_plus_void_,
) -> i32 {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let init: Value<i32> = Rc::new(RefCell::new(init));
    let op: Value<std_plus_void_> = Rc::new(RefCell::new(op));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let __rhs = ({
                std_plus_void_::operator_call_1_int_int_ref(
                    LvalueRef::bind(op.as_pointer()),
                    RvalueRef::bind(init.as_pointer()),
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                )
            });
            (*init.borrow_mut()) = __rhs;
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return (*init.borrow());
}
pub fn transform_reduce_7(
    first1: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    init: i32,
    op1: std_plus_void_,
    op2: std_equal_to_void_,
) -> i32 {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let init: Value<i32> = Rc::new(RefCell::new(init));
    let op1: Value<std_plus_void_> = Rc::new(RefCell::new(op1));
    let op2: Value<std_equal_to_void_> = Rc::new(RefCell::new(op2));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_108: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = ({
                    temporary!(
                        __tmp_108 = Rc::new(RefCell::new(
                            ({
                                std_equal_to_void_ :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(op2 .as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first1 ).clone()).bind_lvalue_const())).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first2 ).clone()).bind_lvalue_const())).as_pointer() ) , )
                            })
                        ))
                    );
                    std_plus_void_::operator_call_1_int__Bool(
                        LvalueRef::bind(op1.as_pointer()),
                        RvalueRef::bind(init.as_pointer()),
                        RvalueRef::bind(__tmp_108.as_pointer()),
                    )
                });
                (*init.borrow_mut()) = __rhs
            };
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    return (*init.borrow());
}
pub fn transform_reduce_23(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    init: i32,
    op1: std_plus_void_,
    op2: std_equal_to_void_,
) -> i32 {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let init: Value<i32> = Rc::new(RefCell::new(init));
    let op1: Value<std_plus_void_> = Rc::new(RefCell::new(op1));
    let op2: Value<std_equal_to_void_> = Rc::new(RefCell::new(op2));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_109: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = ({
                    temporary!(
                        __tmp_109 = Rc::new(RefCell::new(
                            ({
                                std_equal_to_void_::operator_call_1_int_ref_int_ref(
                                    LvalueRef::bind(op2.as_pointer()),
                                    LvalueRef::bind(
                                        (Indirection::indirection(
                                            ((first1).clone()).bind_lvalue_const(),
                                        ))
                                        .as_pointer(),
                                    ),
                                    LvalueRef::bind(
                                        (Indirection::indirection(
                                            ((first2).clone()).bind_lvalue_const(),
                                        ))
                                        .as_pointer(),
                                    ),
                                )
                            })
                        ))
                    );
                    std_plus_void_::operator_call_1_int__Bool(
                        LvalueRef::bind(op1.as_pointer()),
                        RvalueRef::bind(init.as_pointer()),
                        RvalueRef::bind(__tmp_109.as_pointer()),
                    )
                });
                (*init.borrow_mut()) = __rhs
            };
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    return (*init.borrow());
}
pub fn transform_reduce_8(
    __return: Ptr<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    init: ParameterObject<Vec<i8>>,
    op1: std_plus_void_,
    op2: FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let init = init.as_pointer();
    let op1: Value<std_plus_void_> = Rc::new(RefCell::new(op1));
    let op2: Value<FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>> = Rc::new(RefCell::new(op2));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_111: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_110: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    init .write( (temporary!(__tmp_110, ( { temporary!(__tmp_111, ( { (*op2.borrow()) .call ( __tmp_111.as_pointer() , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , ) } ) ); std_plus_void_ :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char_ ( LvalueRef::bind(op1 .as_pointer() ) , __tmp_110.as_pointer() , RvalueRef ::bind ( (init ).clone() ) , RvalueRef ::bind ( __tmp_111.as_pointer() ) , ) } ) ) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
                }
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write(init.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    return;
}
pub fn transform_reduce_24(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    init: i32,
    op1: std_plus_void_,
    op2: FnPtr<fn(LvalueRef<Const<i32>>) -> i32>,
) -> i32 {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let init: Value<i32> = Rc::new(RefCell::new(init));
    let op1: Value<std_plus_void_> = Rc::new(RefCell::new(op1));
    let op2: Value<FnPtr<fn(LvalueRef<Const<i32>>) -> i32>> = Rc::new(RefCell::new(op2));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_112: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = ({
                    temporary!(
                        __tmp_112 = Rc::new(RefCell::new(
                            ({
                                (*op2.borrow()).call(LvalueRef::bind(
                                    (Indirection::indirection(
                                        ((first).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ))
                            })
                        ))
                    );
                    std_plus_void_::operator_call_1_int_int(
                        LvalueRef::bind(op1.as_pointer()),
                        RvalueRef::bind(init.as_pointer()),
                        RvalueRef::bind(__tmp_112.as_pointer()),
                    )
                });
                (*init.borrow_mut()) = __rhs
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return (*init.borrow());
}
pub fn transform_exclusive_scan_16(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    out: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    init: ParameterObject<Vec<i8>>,
    op1: std_plus_void_,
    op2: FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let init = init.as_pointer();
    let op1: Value<std_plus_void_> = Rc::new(RefCell::new(op1));
    let op2: Value<FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>> = Rc::new(RefCell::new(op2));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let sum: Value<Vec<i8>> = Rc::new(RefCell::new((*init.upgrade().deref()).clone()));
            let _dtor_sum = DestroyGuard::new(&sum);
            {
                temporary!(__tmp_114: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_113: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    init .write( (temporary!(__tmp_113, ( { temporary!(__tmp_114, ( { (*op2.borrow()) .call ( __tmp_114.as_pointer() , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , ) } ) ); std_plus_void_ :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char_ ( LvalueRef::bind(op1 .as_pointer() ) , __tmp_113.as_pointer() , RvalueRef ::bind ( (init ).clone() ) , RvalueRef ::bind ( __tmp_114.as_pointer() ) , ) } ) ) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
                }
            };
            match ((Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),) {
                (__tmp_115,) => {
                    __tmp_115.write({ (*sum.borrow_mut()).take_chars() });
                }
            };
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn transform_exclusive_scan_32(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    init: i32,
    op1: std_plus_void_,
    op2: FnPtr<fn(LvalueRef<Const<i32>>) -> i32>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let init: Value<i32> = Rc::new(RefCell::new(init));
    let op1: Value<std_plus_void_> = Rc::new(RefCell::new(op1));
    let op2: Value<FnPtr<fn(LvalueRef<Const<i32>>) -> i32>> = Rc::new(RefCell::new(op2));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let mut sum: i32 = (*init.borrow());
            {
                temporary!(__tmp_116: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = ({
                    temporary!(
                        __tmp_116 = Rc::new(RefCell::new(
                            ({
                                (*op2.borrow()).call(LvalueRef::bind(
                                    (Indirection::indirection(
                                        ((first).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ))
                            })
                        ))
                    );
                    std_plus_void_::operator_call_1_int_int(
                        LvalueRef::bind(op1.as_pointer()),
                        RvalueRef::bind(init.as_pointer()),
                        RvalueRef::bind(__tmp_116.as_pointer()),
                    )
                });
                (*init.borrow_mut()) = __rhs
            };
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(sum);
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn transform_inclusive_scan_15(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    out: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    op1: std_plus_void_,
    op2: FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>,
    init: ParameterObject<Vec<i8>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let init = init.as_pointer();
    let op1: Value<std_plus_void_> = Rc::new(RefCell::new(op1));
    let op2: Value<FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>> = Rc::new(RefCell::new(op2));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_118: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_117: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    init .write( (temporary!(__tmp_117, ( { temporary!(__tmp_118, ( { (*op2.borrow()) .call ( __tmp_118.as_pointer() , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , ) } ) ); std_plus_void_ :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char_ ( LvalueRef::bind(op1 .as_pointer() ) , __tmp_117.as_pointer() , RvalueRef ::bind ( (init ).clone() ) , RvalueRef ::bind ( __tmp_118.as_pointer() ) , ) } ) ) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
                }
            };
            match ((Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),) {
                (__tmp_119,) => {
                    __tmp_119.write(({ (*init.upgrade().deref()).clone() }));
                }
            };
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn transform_inclusive_scan_31(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    op1: std_plus_void_,
    op2: FnPtr<fn(LvalueRef<Const<i32>>) -> i32>,
    init: i32,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let op1: Value<std_plus_void_> = Rc::new(RefCell::new(op1));
    let op2: Value<FnPtr<fn(LvalueRef<Const<i32>>) -> i32>> = Rc::new(RefCell::new(op2));
    let init: Value<i32> = Rc::new(RefCell::new(init));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_120: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = ({
                    temporary!(
                        __tmp_120 = Rc::new(RefCell::new(
                            ({
                                (*op2.borrow()).call(LvalueRef::bind(
                                    (Indirection::indirection(
                                        ((first).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ))
                            })
                        ))
                    );
                    std_plus_void_::operator_call_1_int_int(
                        LvalueRef::bind(op1.as_pointer()),
                        RvalueRef::bind(init.as_pointer()),
                        RvalueRef::bind(__tmp_120.as_pointer()),
                    )
                });
                (*init.borrow_mut()) = __rhs
            };
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write({ (*init.borrow()) });
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn transform_inclusive_scan_14(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    out: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    op1: std_plus_void_,
    op2: FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let op1: Value<std_plus_void_> = Rc::new(RefCell::new(op1));
    let op2: Value<FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>> = Rc::new(RefCell::new(op2));
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
        return;
    }
    object!(sum, (Vec<i8>), |sum| ({
        (*op2.borrow()).call(
            sum.clone(),
            LvalueRef::bind(
                (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
            ),
        )
    }));
    match ((Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),) {
        (__tmp_121,) => {
            __tmp_121.write(({ (*sum.borrow()).clone() }));
        }
    };
    PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_123: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_122: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    (*sum.borrow_mut()) = (temporary!(__tmp_122, ( { temporary!(__tmp_123, ( { (*op2.borrow()) .call ( __tmp_123.as_pointer() , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , ) } ) ); std_plus_void_ :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char_ ( LvalueRef::bind(op1 .as_pointer() ) , __tmp_122.as_pointer() , RvalueRef ::bind ( sum .as_pointer() ) , RvalueRef ::bind ( __tmp_123.as_pointer() ) , ) } ) ) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ;
                }
            };
            match ((Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),) {
                (__tmp_124,) => {
                    __tmp_124.write(({ (*sum.borrow()).clone() }));
                }
            };
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn transform_inclusive_scan_30(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    op1: std_plus_void_,
    op2: FnPtr<fn(LvalueRef<Const<i32>>) -> i32>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let op1: Value<std_plus_void_> = Rc::new(RefCell::new(op1));
    let op2: Value<FnPtr<fn(LvalueRef<Const<i32>>) -> i32>> = Rc::new(RefCell::new(op2));
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
        return;
    }
    let sum: Value<i32> = Rc::new(RefCell::new(
        ({
            (*op2.borrow()).call(LvalueRef::bind(
                (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
            ))
        }),
    ));
    (Indirection::indirection(((out).clone()).bind_lvalue_const()))
        .as_pointer()
        .write({ (*sum.borrow()) });
    PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_125: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = ({
                    temporary!(
                        __tmp_125 = Rc::new(RefCell::new(
                            ({
                                (*op2.borrow()).call(LvalueRef::bind(
                                    (Indirection::indirection(
                                        ((first).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ))
                            })
                        ))
                    );
                    std_plus_void_::operator_call_1_int_int(
                        LvalueRef::bind(op1.as_pointer()),
                        RvalueRef::bind(sum.as_pointer()),
                        RvalueRef::bind(__tmp_125.as_pointer()),
                    )
                });
                (*sum.borrow_mut()) = __rhs
            };
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write({ (*sum.borrow()) });
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn exclusive_scan_13(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    out: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    init: ParameterObject<Vec<i8>>,
    op: std_plus_void_,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let init = init.as_pointer();
    let op: Value<std_plus_void_> = Rc::new(RefCell::new(op));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let sum: Value<Vec<i8>> = Rc::new(RefCell::new((*init.upgrade().deref()).clone()));
            let _dtor_sum = DestroyGuard::new(&sum);
            {
                temporary!(__tmp_126: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    init .write( (temporary!(__tmp_126, std_plus_void_ :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char__ref ( LvalueRef::bind(op .as_pointer() ) , __tmp_126.as_pointer() , RvalueRef ::bind ( (init ).clone() ) , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , ) ) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
                }
            };
            match ((Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),) {
                (__tmp_127,) => {
                    __tmp_127.write({ (*sum.borrow_mut()).take_chars() });
                }
            };
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn exclusive_scan_29(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    init: i32,
    op: std_plus_void_,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let init: Value<i32> = Rc::new(RefCell::new(init));
    let op: Value<std_plus_void_> = Rc::new(RefCell::new(op));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let mut sum: i32 = (*init.borrow());
            let __rhs = ({
                std_plus_void_::operator_call_1_int_int_ref(
                    LvalueRef::bind(op.as_pointer()),
                    RvalueRef::bind(init.as_pointer()),
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                )
            });
            (*init.borrow_mut()) = __rhs;
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(sum);
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn exclusive_scan_12(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    out: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    init: ParameterObject<Vec<i8>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let init = init.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let sum: Value<Vec<i8>> = Rc::new(RefCell::new((*init.upgrade().deref()).clone()));
            let _dtor_sum = DestroyGuard::new(&sum);
            {
                temporary!(__tmp_128: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    init.write(
                        (temporary!(
                            __tmp_128 = Rc::new(RefCell::new({
                                let mut __s = (init.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
                                __s.append_chars(
                                    (*(Indirection::indirection(
                                        ((first).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer()
                                    .upgrade()
                                    .deref())
                                    .chars(),
                                );
                                __s
                            }))
                        ))
                        .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                    );
                }
            };
            match ((Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),) {
                (__tmp_129,) => {
                    __tmp_129.write({ (*sum.borrow_mut()).take_chars() });
                }
            };
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn exclusive_scan_28(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i32,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let mut sum: i32 = init;
            init = (init
                + ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()));
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(sum);
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn inclusive_scan_11(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    out: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    op: std_plus_void_,
    init: ParameterObject<Vec<i8>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let init = init.as_pointer();
    let op: Value<std_plus_void_> = Rc::new(RefCell::new(op));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_130: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    init .write( (temporary!(__tmp_130, std_plus_void_ :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char__ref ( LvalueRef::bind(op .as_pointer() ) , __tmp_130.as_pointer() , RvalueRef ::bind ( (init ).clone() ) , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , ) ) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
                }
            };
            match ((Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),) {
                (__tmp_131,) => {
                    __tmp_131.write(({ (*init.upgrade().deref()).clone() }));
                }
            };
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn inclusive_scan_27(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    op: std_plus_void_,
    init: i32,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let op: Value<std_plus_void_> = Rc::new(RefCell::new(op));
    let init: Value<i32> = Rc::new(RefCell::new(init));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let __rhs = ({
                std_plus_void_::operator_call_1_int_int_ref(
                    LvalueRef::bind(op.as_pointer()),
                    RvalueRef::bind(init.as_pointer()),
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                )
            });
            (*init.borrow_mut()) = __rhs;
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write({ (*init.borrow()) });
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn inclusive_scan_10(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    out: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    op: std_plus_void_,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let op: Value<std_plus_void_> = Rc::new(RefCell::new(op));
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
        return;
    }
    let sum: Value<Vec<i8>> = Rc::new(RefCell::new(
        (*(Indirection::indirection(((first).clone()).bind_lvalue_const()))
            .as_pointer()
            .upgrade()
            .deref())
        .clone(),
    ));
    let _dtor_sum = DestroyGuard::new(&sum);
    match ((Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),) {
        (__tmp_132,) => {
            __tmp_132.write(({ (*sum.borrow()).clone() }));
        }
    };
    PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_133: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    (*sum.borrow_mut()) = (temporary!(__tmp_133, std_plus_void_ :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char__ref ( LvalueRef::bind(op .as_pointer() ) , __tmp_133.as_pointer() , RvalueRef ::bind ( sum .as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , ) ) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ;
                }
            };
            match ((Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),) {
                (__tmp_134,) => {
                    __tmp_134.write(({ (*sum.borrow()).clone() }));
                }
            };
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn inclusive_scan_26(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    op: std_plus_void_,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let op: Value<std_plus_void_> = Rc::new(RefCell::new(op));
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
        return;
    }
    let sum: Value<i32> = Rc::new(RefCell::new(
        ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
            .as_pointer()
            .read()),
    ));
    (Indirection::indirection(((out).clone()).bind_lvalue_const()))
        .as_pointer()
        .write({ (*sum.borrow()) });
    PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let __rhs = ({
                std_plus_void_::operator_call_1_int_int_ref(
                    LvalueRef::bind(op.as_pointer()),
                    RvalueRef::bind(sum.as_pointer()),
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                )
            });
            (*sum.borrow_mut()) = __rhs;
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write({ (*sum.borrow()) });
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn inclusive_scan_9(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    out: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
        return;
    }
    let sum: Value<Vec<i8>> = Rc::new(RefCell::new(
        (*(Indirection::indirection(((first).clone()).bind_lvalue_const()))
            .as_pointer()
            .upgrade()
            .deref())
        .clone(),
    ));
    let _dtor_sum = DestroyGuard::new(&sum);
    match ((Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),) {
        (__tmp_135,) => {
            __tmp_135.write(({ (*sum.borrow()).clone() }));
        }
    };
    PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_136: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    (*sum.borrow_mut()) = (temporary!(
                        __tmp_136 = Rc::new(RefCell::new({
                            let mut __s = ({ (*sum.borrow_mut()).take_chars() });
                            __s.append_chars(
                                (*(Indirection::indirection(
                                    ((first).clone()).bind_lvalue_const(),
                                ))
                                .as_pointer()
                                .upgrade()
                                .deref())
                                .chars(),
                            );
                            __s
                        }))
                    ))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
                }
            };
            match ((Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),) {
                (__tmp_137,) => {
                    __tmp_137.write(({ (*sum.borrow()).clone() }));
                }
            };
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn inclusive_scan_25(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
        return;
    }
    let mut sum: i32 = ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
        .as_pointer()
        .read());
    (Indirection::indirection(((out).clone()).bind_lvalue_const()))
        .as_pointer()
        .write(sum);
    PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            sum = (sum
                + ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()));
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(sum);
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn partial_sum_17(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    out: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
        return;
    }
    let sum: Value<Vec<i8>> = Rc::new(RefCell::new(
        (*(Indirection::indirection(((first).clone()).bind_lvalue_const()))
            .as_pointer()
            .upgrade()
            .deref())
        .clone(),
    ));
    let _dtor_sum = DestroyGuard::new(&sum);
    match ((Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),) {
        (__tmp_138,) => {
            __tmp_138.write(({ (*sum.borrow()).clone() }));
        }
    };
    PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_139: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    (*sum.borrow_mut()) = (temporary!(
                        __tmp_139 = Rc::new(RefCell::new({
                            let mut __s = ({ (*sum.borrow_mut()).take_chars() });
                            __s.append_chars(
                                (*(Indirection::indirection(
                                    ((first).clone()).bind_lvalue_const(),
                                ))
                                .as_pointer()
                                .upgrade()
                                .deref())
                                .chars(),
                            );
                            __s
                        }))
                    ))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
                }
            };
            match ((Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),) {
                (__tmp_140,) => {
                    __tmp_140.write(({ (*sum.borrow()).clone() }));
                }
            };
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn partial_sum_33(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
        return;
    }
    let mut sum: i32 = ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
        .as_pointer()
        .read());
    (Indirection::indirection(((out).clone()).bind_lvalue_const()))
        .as_pointer()
        .write(sum);
    PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            sum = (sum
                + ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()));
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(sum);
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn partial_sum_18(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    out: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    op: FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>, LvalueRef<Const<Vec<i8>>>)>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let op: Value<FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>, LvalueRef<Const<Vec<i8>>>)>> =
        Rc::new(RefCell::new(op));
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
        return;
    }
    let sum: Value<Vec<i8>> = Rc::new(RefCell::new(
        (*(Indirection::indirection(((first).clone()).bind_lvalue_const()))
            .as_pointer()
            .upgrade()
            .deref())
        .clone(),
    ));
    let _dtor_sum = DestroyGuard::new(&sum);
    match ((Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),) {
        (__tmp_141,) => {
            __tmp_141.write(({ (*sum.borrow()).clone() }));
        }
    };
    PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_142: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    (*sum.borrow_mut()) = (temporary!(
                        __tmp_142,
                        ({
                            (*op.borrow()).call(
                                __tmp_142.as_pointer(),
                                LvalueRef::bind(sum.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        ((first).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        })
                    ))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
                }
            };
            match ((Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),) {
                (__tmp_143,) => {
                    __tmp_143.write(({ (*sum.borrow()).clone() }));
                }
            };
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn partial_sum_34(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    op: FnPtr<fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> i32>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let op: Value<FnPtr<fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> i32>> =
        Rc::new(RefCell::new(op));
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
        return;
    }
    let sum: Value<i32> = Rc::new(RefCell::new(
        ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
            .as_pointer()
            .read()),
    ));
    (Indirection::indirection(((out).clone()).bind_lvalue_const()))
        .as_pointer()
        .write({ (*sum.borrow()) });
    PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let __rhs = ({
                (*op.borrow()).call(
                    LvalueRef::bind(sum.as_pointer()),
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                )
            });
            (*sum.borrow_mut()) = __rhs;
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write({ (*sum.borrow()) });
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn adjacent_difference_19(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    out: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    op: std_plus_void_,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let op: Value<std_plus_void_> = Rc::new(RefCell::new(op));
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
        return;
    }
    let previous: Value<Vec<i8>> = Rc::new(RefCell::new(
        (*(Indirection::indirection(((first).clone()).bind_lvalue_const()))
            .as_pointer()
            .upgrade()
            .deref())
        .clone(),
    ));
    let _dtor_previous = DestroyGuard::new(&previous);
    match ((Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),) {
        (__tmp_144,) => {
            __tmp_144.write(({ (*previous.borrow()).clone() }));
        }
    };
    PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let value: Value<Vec<i8>> = Rc::new(RefCell::new(
                (*(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .upgrade()
                    .deref())
                .clone(),
            ));
            let _dtor_value = DestroyGuard::new(&value);
            {
                temporary!(__tmp_147: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                match ((Indirection::indirection(((out ).clone()).bind_lvalue_const())).as_pointer() , temporary!(__tmp_147, std_plus_void_ :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char_ ( LvalueRef::bind(op .as_pointer() ) , __tmp_147.as_pointer() , LvalueRef ::bind ( value .as_pointer() ) , RvalueRef ::bind ( previous .as_pointer() ) , ) ),) { (__tmp_145, __tmp_146,) => { {__tmp_145 .write( __tmp_146.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
} } }
            };
            {
                (*previous.borrow_mut()) = { (*value.borrow_mut()).take_chars() };
            };
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn adjacent_difference_35(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    op: std_plus_void_,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let op: Value<std_plus_void_> = Rc::new(RefCell::new(op));
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
        return;
    }
    let previous: Value<i32> = Rc::new(RefCell::new(
        ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
            .as_pointer()
            .read()),
    ));
    (Indirection::indirection(((out).clone()).bind_lvalue_const()))
        .as_pointer()
        .write({ (*previous.borrow()) });
    PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let value: Value<i32> = Rc::new(RefCell::new(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()),
            ));
            let __rhs = ({
                std_plus_void_::operator_call_1_int_ref_int(
                    LvalueRef::bind(op.as_pointer()),
                    LvalueRef::bind(value.as_pointer()),
                    RvalueRef::bind(previous.as_pointer()),
                )
            });
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(__rhs);
            (*previous.borrow_mut()) = (*value.borrow());
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
