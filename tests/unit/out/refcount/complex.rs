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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_complex_float_ {
    #[offset(0)]
    re_: f32,
    #[offset(4)]
    im_: f32,
}
impl std_complex_float_ {
    pub fn constructor_1(this: Ptr<Self>, re: LvalueRef<Const<f32>>, im: LvalueRef<Const<f32>>) {
        let re = re.const_cast();
        let im = im.const_cast();
        field!(this, re_).write((re.read()));
        field!(this, im_).write((im.read()));
    }
    pub fn real_3(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.const_cast();
        return this.with(|__s| __s.re_);
    }
    pub fn imag_4(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.const_cast();
        return this.with(|__s| __s.im_);
    }
    pub fn operator_mul_assign_15_float(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_float_>>,
    ) -> LvalueRef<std_complex_float_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        let mut c: f32 = ({ std_complex_float_::real_3(LvalueRef::bind((other).clone())) });
        let mut d: f32 = ({ std_complex_float_::imag_4(LvalueRef::bind((other).clone())) });
        let mut re: f32 = ((this.with(|__s| __s.re_) * c) - (this.with(|__s| __s.im_) * d));
        field!(this, im_).write(((this.with(|__s| __s.re_) * d) + (this.with(|__s| __s.im_) * c)));
        field!(this, re_).write(re);
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_complex_double_ {
    #[offset(0)]
    re_: f64,
    #[offset(8)]
    im_: f64,
}
impl std_complex_double_ {
    pub fn constructor_1(this: Ptr<Self>, re: LvalueRef<Const<f64>>, im: LvalueRef<Const<f64>>) {
        let re = re.const_cast();
        let im = im.const_cast();
        field!(this, re_).write((re.read()));
        field!(this, im_).write((im.read()));
    }
    pub fn real_3(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return this.with(|__s| __s.re_);
    }
    pub fn imag_4(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return this.with(|__s| __s.im_);
    }
    pub fn real_5(this: LvalueRef<Self>, mut re: f64) {
        let this = this.as_pointer();
        field!(this, re_).write(re);
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<f64>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            let __rhs = (value.read());
            field!(this, re_).with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_13_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        let __rhs = ({ std_complex_double_::real_3(LvalueRef::bind((other).clone())) });
        {
            field!(this, re_).with_mut(|__v| *__v = *__v + __rhs)
        };
        let __rhs = ({ std_complex_double_::imag_4(LvalueRef::bind((other).clone())) });
        {
            field!(this, im_).with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign_14_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        let __rhs = ({ std_complex_double_::real_3(LvalueRef::bind((other).clone())) });
        {
            field!(this, re_).with_mut(|__v| *__v = *__v - __rhs)
        };
        let __rhs = ({ std_complex_double_::imag_4(LvalueRef::bind((other).clone())) });
        {
            field!(this, im_).with_mut(|__v| *__v = *__v - __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_mul_assign_15_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        let mut c: f64 = ({ std_complex_double_::real_3(LvalueRef::bind((other).clone())) });
        let mut d: f64 = ({ std_complex_double_::imag_4(LvalueRef::bind((other).clone())) });
        let mut re: f64 = ((this.with(|__s| __s.re_) * c) - (this.with(|__s| __s.im_) * d));
        field!(this, im_).write(((this.with(|__s| __s.re_) * d) + (this.with(|__s| __s.im_) * c)));
        field!(this, re_).write(re);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_div_assign_16_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        let mut c: f64 = ({ std_complex_double_::real_3(LvalueRef::bind((other).clone())) });
        let mut d: f64 = ({ std_complex_double_::imag_4(LvalueRef::bind((other).clone())) });
        let mut scale: i32 = 0;
        let mut exponent: f64 = libcc2rs::math::logb((((c).abs()).max(((d).abs()))));
        if (exponent).is_finite() {
            scale = (exponent as i32);
            c = libcc2rs::math::scalbn((c), (-scale));
            d = libcc2rs::math::scalbn((d), (-scale));
        }
        let mut norm: f64 = ((c * c) + (d * d));
        let mut re: f64 = libcc2rs::math::scalbn(
            (((this.with(|__s| __s.re_) * c) + (this.with(|__s| __s.im_) * d)) / norm),
            (-scale),
        );
        let __rhs = libcc2rs::math::scalbn(
            (((this.with(|__s| __s.im_) * c) - (this.with(|__s| __s.re_) * d)) / norm),
            (-scale),
        );
        field!(this, im_).write(__rhs);
        field!(this, re_).write(re);
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_add_0(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<f64>>,
) -> std_complex_double_ {
    let a = a.const_cast();
    let b = b.const_cast();
    let result: Value<std_complex_double_> = Rc::new(RefCell::new(a.read()));
    std_complex_double_::operator_add_assign(
        LvalueRef::bind(result.as_pointer()),
        LvalueRef::bind((b).clone()),
    );
    return (*result.borrow());
}
pub fn operator_add_1(
    a: LvalueRef<Const<f64>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let a = a.const_cast();
    let b = b.const_cast();
    object!(result, (std_complex_double_), |result| {
        temporary!(__tmp_0: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_complex_double_::constructor_1(
            result.clone(),
            LvalueRef::bind((a).clone()),
            LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(0_f64)))),
        )
    });
    std_complex_double_::operator_add_assign_13_double(
        LvalueRef::bind(result.as_pointer()),
        LvalueRef::bind((b).clone()),
    );
    return (*result.borrow());
}
pub fn operator_mul_2(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let a = a.const_cast();
    let b = b.const_cast();
    let result: Value<std_complex_double_> = Rc::new(RefCell::new(a.read()));
    std_complex_double_::operator_mul_assign_15_double(
        LvalueRef::bind(result.as_pointer()),
        LvalueRef::bind((b).clone()),
    );
    return (*result.borrow());
}
pub fn operator_eq_3(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ({ std_complex_double_::real_3(LvalueRef::bind((a).clone())) }) } == {
        ({ std_complex_double_::real_3(LvalueRef::bind((b).clone())) })
    }) && ({ ({ std_complex_double_::imag_4(LvalueRef::bind((a).clone())) }) } == {
        ({ std_complex_double_::imag_4(LvalueRef::bind((b).clone())) })
    });
}
pub fn operator_eq_4(a: LvalueRef<Const<std_complex_double_>>, b: LvalueRef<Const<f64>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ({ std_complex_double_::real_3(LvalueRef::bind((a).clone())) }) } == { (b.read()) })
        && (({ std_complex_double_::imag_4(LvalueRef::bind((a).clone())) }) == 0_f64);
}
pub fn operator_ne_5(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ operator_eq_3(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn operator_shl_6(
    os: LvalueRef<Stream>,
    value: LvalueRef<Const<std_complex_double_>>,
) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    let value = value.const_cast();
    let str: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
    let _dtor_str = DestroyGuard::new(&str);
    {
        let mut __tmp_1 = { (*os.upgrade().deref()).flags() };
        (*str.borrow_mut()).set_flags((__tmp_1), !0)
    };
    {
        let mut __tmp_2 = { (*os.upgrade().deref()).precision() };
        (*str.borrow_mut()).set_precision((__tmp_2))
    };
    {
        match (
            {
                match (
                    {
                        (*str.borrow_mut()).put(('(' as i8));
                        str.as_pointer()
                    },
                    { ({ std_complex_double_::real_3(LvalueRef::bind((value).clone())) }) },
                ) {
                    (__tmp_4, mut __tmp_5) => {
                        __tmp_4.with_mut(|__v: &mut Stream| __v.put((__tmp_5)));
                    }
                };
                {
                    (*str.borrow_mut()).put((',' as i8));
                    str.as_pointer()
                }
            },
            { ({ std_complex_double_::imag_4(LvalueRef::bind((value).clone())) }) },
        ) {
            (__tmp_3, mut __tmp_6) => {
                __tmp_3.with_mut(|__v: &mut Stream| __v.put((__tmp_6)));
            }
        };
        {
            (*str.borrow_mut()).put((')' as i8));
        }
    };
    return LvalueRef::bind({
        let mut __tmp_7 = { bytes_to_string((*str.borrow()).contents().to_vec()) };
        os.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_7))));
        (os).clone()
    });
}
pub fn abs_7(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.const_cast();
    return ({ std_complex_double_::real_3(LvalueRef::bind((value).clone())) })
        .hypot(({ std_complex_double_::imag_4(LvalueRef::bind((value).clone())) }));
}
pub fn arg_8(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.const_cast();
    return ({ std_complex_double_::imag_4(LvalueRef::bind((value).clone())) })
        .atan2(({ std_complex_double_::real_3(LvalueRef::bind((value).clone())) }));
}
pub fn norm_9(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.const_cast();
    return ({
        (({ std_complex_double_::real_3(LvalueRef::bind((value).clone())) })
            * ({ std_complex_double_::real_3(LvalueRef::bind((value).clone())) }))
    } + {
        (({ std_complex_double_::imag_4(LvalueRef::bind((value).clone())) })
            * ({ std_complex_double_::imag_4(LvalueRef::bind((value).clone())) }))
    });
}
pub fn conj_10(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.const_cast();
    return {
        temporary!(__tmp_8: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_complex_double_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_complex_double_::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_8 = Rc::new(RefCell::new(
                        ({ std_complex_double_::real_3(LvalueRef::bind((value).clone()),) })
                    ))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_9 = Rc::new(RefCell::new(
                        -({ std_complex_double_::imag_4(LvalueRef::bind((value).clone()),) })
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn polar_11(rho: LvalueRef<Const<f64>>, theta: LvalueRef<Const<f64>>) -> std_complex_double_ {
    let rho = rho.const_cast();
    let theta = theta.const_cast();
    return {
        temporary!(__tmp_10: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_complex_double_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_complex_double_::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_10 = Rc::new(RefCell::new(({ (rho.read()) } * { (theta.read()).cos() })))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_11 = Rc::new(RefCell::new(({ (rho.read()) } * { (theta.read()).sin() })))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn exp_12(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.const_cast();
    return {
        temporary!(__tmp_12: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_12 = Rc::new(RefCell::new(
                    ({ std_complex_double_::real_3(LvalueRef::bind((value).clone()),) }).exp()
                ))
            );
            temporary!(
                __tmp_13 = Rc::new(RefCell::new(
                    ({ std_complex_double_::imag_4(LvalueRef::bind((value).clone()),) })
                ))
            );
            polar_11(
                LvalueRef::bind(__tmp_12.as_pointer()),
                LvalueRef::bind(__tmp_13.as_pointer()),
            )
        })
    };
}
pub fn log_13(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.const_cast();
    return {
        temporary!(__tmp_14: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_complex_double_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_complex_double_::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_14 = Rc::new(RefCell::new(
                        ({ abs_7(LvalueRef::bind((value).clone()),) }).ln()
                    ))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_15 =
                        Rc::new(RefCell::new(({ arg_8(LvalueRef::bind((value).clone()),) })))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn sqrt_14(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.const_cast();
    let mut x: f64 = ({ std_complex_double_::real_3(LvalueRef::bind((value).clone())) });
    let mut y: f64 = ({ std_complex_double_::imag_4(LvalueRef::bind((value).clone())) });
    if (x == 0_f64) {
        let t: Value<f64> = Rc::new(RefCell::new(((y).abs() / 2_f64).sqrt()));
        return {
            temporary!(__tmp_16: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_complex_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_complex_double_::constructor_1(
                    __v.as_pointer(),
                    LvalueRef::bind(t.as_pointer()),
                    LvalueRef::bind(temporary!(
                        __tmp_16 = Rc::new(RefCell::new(if (y < 0_f64) {
                            -(*t.borrow())
                        } else {
                            (*t.borrow())
                        }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    let mut t: f64 =
        (2_f64 * ({ ({ abs_7(LvalueRef::bind((value).clone())) }) } + { (x).abs() })).sqrt();
    let u: Value<f64> = Rc::new(RefCell::new((t / 2_f64)));
    if (x > 0_f64) {
        return {
            temporary!(__tmp_17: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_complex_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_complex_double_::constructor_1(
                    __v.as_pointer(),
                    LvalueRef::bind(u.as_pointer()),
                    LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new((y / t))))),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    return {
        temporary!(__tmp_18: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_complex_double_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_complex_double_::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_18 = Rc::new(RefCell::new(((y).abs() / t)))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_19 = Rc::new(RefCell::new(if (y < 0_f64) {
                        -(*u.borrow())
                    } else {
                        (*u.borrow())
                    }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn pow_15(
    x: LvalueRef<Const<std_complex_double_>>,
    y: LvalueRef<Const<i32>>,
) -> std_complex_double_ {
    let x = x.const_cast();
    let y = y.const_cast();
    if {
        temporary!(__tmp_20: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_20 = Rc::new(RefCell::new(0_f64)));
            operator_eq_4(
                LvalueRef::bind((x).clone()),
                LvalueRef::bind(__tmp_20.as_pointer()),
            )
        })
    } {
        return {
            temporary!(__tmp_21: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_22: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_23: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_24: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if ((y.read()) == 0_i32) {
                {
                    let __v: Value<std_complex_double_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_complex_double_::constructor_1(
                        __v.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(1_f64)))),
                        LvalueRef::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(0_f64)))),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            } else {
                {
                    let __v: Value<std_complex_double_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_complex_double_::constructor_1(
                        __v.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(0_f64)))),
                        LvalueRef::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(0_f64)))),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            }
        };
    }
    if (({ std_complex_double_::imag_4(LvalueRef::bind((x).clone())) }) == 0_f64)
        && (({ std_complex_double_::real_3(LvalueRef::bind((x).clone())) }) > 0_f64)
    {
        return {
            temporary!(__tmp_25: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_26: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_complex_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_complex_double_::constructor_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_25 = Rc::new(RefCell::new(
                            ({ std_complex_double_::real_3(LvalueRef::bind((x).clone()),) })
                                .powf(((y.read()) as f64))
                        ))
                    )),
                    LvalueRef::bind(temporary!(__tmp_26 = Rc::new(RefCell::new(0_f64)))),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    let t: Value<std_complex_double_> =
        Rc::new(RefCell::new(({ log_13(LvalueRef::bind((x).clone())) })));
    return {
        temporary!(__tmp_27: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_27 = Rc::new(RefCell::new(
                    ({ ((y.read()) as f64) } * {
                        ({ std_complex_double_::real_3(LvalueRef::bind(t.as_pointer())) })
                    })
                    .exp()
                ))
            );
            temporary!(
                __tmp_28 = Rc::new(RefCell::new(
                    ({ ((y.read()) as f64) } * {
                        ({ std_complex_double_::imag_4(LvalueRef::bind(t.as_pointer())) })
                    })
                ))
            );
            polar_11(
                LvalueRef::bind(__tmp_27.as_pointer()),
                LvalueRef::bind(__tmp_28.as_pointer()),
            )
        })
    };
}
pub fn operator_literal_i_16(mut value: u64) -> std_complex_double_ {
    return {
        temporary!(__tmp_29: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_complex_double_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_complex_double_::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(0_f64)))),
                LvalueRef::bind(temporary!(__tmp_30 = Rc::new(RefCell::new((value as f64))))),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, (std_complex_double_), |a| {
        temporary!(__tmp_31: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_complex_double_::constructor_1(
            a.clone(),
            LvalueRef::bind(temporary!(__tmp_31 = Rc::new(RefCell::new(1_f64)))),
            LvalueRef::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(2_f64)))),
        )
    });
    object!(b, (std_complex_double_), |b| {
        temporary!(__tmp_33: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_complex_double_::constructor_1(
            b.clone(),
            LvalueRef::bind(temporary!(__tmp_33 = Rc::new(RefCell::new(3_f64)))),
            LvalueRef::bind(temporary!(
                __tmp_34 = Rc::new(RefCell::new((-1_i32 as f64)))
            )),
        )
    });
    let c: Value<std_complex_double_> = Rc::new(RefCell::new({
        temporary!(__tmp_35: Value<std_complex_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_35 = Rc::new(RefCell::new(
                    ({
                        operator_mul_2(
                            LvalueRef::bind(a.as_pointer()),
                            LvalueRef::bind(b.as_pointer()),
                        )
                    })
                ))
            );
            temporary!(__tmp_36 = Rc::new(RefCell::new(2_f64)));
            operator_add_0(
                LvalueRef::bind(__tmp_35.as_pointer()),
                LvalueRef::bind(__tmp_36.as_pointer()),
            )
        })
    }));
    printf!(
        b"%g %g\n",
        ({ std_complex_double_::real_3(LvalueRef::bind(c.as_pointer()),) }),
        ({ std_complex_double_::imag_4(LvalueRef::bind(c.as_pointer()),) })
    );
    std_complex_double_::operator_div_assign_16_double(
        LvalueRef::bind(c.as_pointer()),
        LvalueRef::bind(b.as_pointer()),
    );
    std_complex_double_::operator_sub_assign_14_double(
        LvalueRef::bind(c.as_pointer()),
        LvalueRef::bind(a.as_pointer()),
    );
    printf!(
        b"%g %g\n",
        ({ std_complex_double_::real_3(LvalueRef::bind(c.as_pointer()),) }),
        ({ std_complex_double_::imag_4(LvalueRef::bind(c.as_pointer()),) })
    );
    printf!(
        b"%g %g %g\n",
        ({ abs_7(LvalueRef::bind(a.as_pointer()),) }),
        ({ arg_8(LvalueRef::bind(a.as_pointer()),) }),
        ({ norm_9(LvalueRef::bind(a.as_pointer()),) })
    );
    let e: Value<std_complex_double_> = Rc::new(RefCell::new({
        temporary!(__tmp_38: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<std_complex_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_37,
                std_complex_double_::constructor_1(
                    __tmp_37.as_pointer(),
                    LvalueRef::bind(temporary!(__tmp_38 = Rc::new(RefCell::new(0_f64)))),
                    LvalueRef::bind(temporary!(__tmp_39 = Rc::new(RefCell::new(1_f64))))
                )
            );
            exp_12(LvalueRef::bind(__tmp_37.as_pointer()))
        })
    }));
    printf!(
        b"%.4f %.4f\n",
        ({ std_complex_double_::real_3(LvalueRef::bind(e.as_pointer()),) }),
        ({ std_complex_double_::imag_4(LvalueRef::bind(e.as_pointer()),) })
    );
    let p: Value<std_complex_double_> = Rc::new(RefCell::new({
        temporary!(__tmp_40: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_40 = Rc::new(RefCell::new(2_f64)));
            temporary!(__tmp_41 = Rc::new(RefCell::new(0.5_f64)));
            polar_11(
                LvalueRef::bind(__tmp_40.as_pointer()),
                LvalueRef::bind(__tmp_41.as_pointer()),
            )
        })
    }));
    printf!(
        b"%.4f %.4f\n",
        ({ std_complex_double_::real_3(LvalueRef::bind(p.as_pointer()),) }),
        ({ std_complex_double_::imag_4(LvalueRef::bind(p.as_pointer()),) })
    );
    {
        temporary!(__tmp_44: Value<std_complex_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (({
            let _os: Ptr<Stream> = match (({
                operator_shl_6(
                    LvalueRef::bind(libcc2rs::cout()),
                    LvalueRef::bind(a.as_pointer()),
                )
            })
            .as_pointer(),)
            {
                (__tmp_43,) => {
                    __tmp_43.with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                    (__tmp_43).clone()
                }
            };
            temporary!(
                __tmp_44 = Rc::new(RefCell::new(
                    ({ conj_10(LvalueRef::bind(b.as_pointer()),) })
                ))
            );
            operator_shl_6(LvalueRef::bind(_os), LvalueRef::bind(__tmp_44.as_pointer()))
        })
        .as_pointer(),)
        {
            (__tmp_42,) => {
                __tmp_42.with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    printf!(
        b"%d %d\n",
        (({
            operator_eq_3(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i32),
        (({
            operator_ne_5(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i32)
    );
    object!(f, (std_complex_float_), |f| {
        temporary!(__tmp_45: Value<f32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<f32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_complex_float_::constructor_1(
            f.clone(),
            LvalueRef::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(2_f32)))),
            LvalueRef::bind(temporary!(__tmp_46 = Rc::new(RefCell::new(0_f32)))),
        )
    });
    {
        temporary!(__tmp_48: Value<f32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<f32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<std_complex_float_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_47,
                std_complex_float_::constructor_1(
                    __tmp_47.as_pointer(),
                    LvalueRef::bind(temporary!(__tmp_48 = Rc::new(RefCell::new(0_f32)))),
                    LvalueRef::bind(temporary!(__tmp_49 = Rc::new(RefCell::new(1_f32))))
                )
            );
            std_complex_float_::operator_mul_assign_15_float(
                LvalueRef::bind(f.as_pointer()),
                LvalueRef::bind(__tmp_47.as_pointer()),
            )
        })
    };
    printf!(
        b"%g %g\n",
        (({ std_complex_float_::real_3(LvalueRef::bind(f.as_pointer()),) }) as f64),
        (-({ std_complex_float_::imag_4(LvalueRef::bind(f.as_pointer()),) }) as f64)
    );
    let l: Value<std_complex_double_> = Rc::new(RefCell::new({
        temporary!(__tmp_50: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<std_complex_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_50 = Rc::new(RefCell::new(3_f64)));
            temporary!(__tmp_51 = Rc::new(RefCell::new(({ operator_literal_i_16(4_u64,) }))));
            operator_add_1(
                LvalueRef::bind(__tmp_50.as_pointer()),
                LvalueRef::bind(__tmp_51.as_pointer()),
            )
        })
    }));
    {
        temporary!(__tmp_52: Value<std_complex_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%g %g\n",
            ({ abs_7(LvalueRef::bind(l.as_pointer()),) }),
            ({
                std_complex_double_::real_3(LvalueRef::bind(temporary!(
                    __tmp_52 = Rc::new(RefCell::new(
                        ({ sqrt_14(LvalueRef::bind(l.as_pointer()),) })
                    ))
                )))
            })
        )
    };
    ({ std_complex_double_::real_5(LvalueRef::bind(a.as_pointer()), 9_f64) });
    {
        temporary!(__tmp_54: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<std_complex_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%g\n",
            ({
                std_complex_double_::real_3(LvalueRef::bind(temporary!(
                    __tmp_53 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_54 = Rc::new(RefCell::new(2)));
                            pow_15(
                                LvalueRef::bind(a.as_pointer()),
                                LvalueRef::bind(__tmp_54.as_pointer()),
                            )
                        })
                    ))
                )))
            })
        )
    };
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
