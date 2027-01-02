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
pub fn __cpp2rust_multiply_1(re: LvalueRef<f32>, im: LvalueRef<f32>, mut c: f32, mut d: f32) {
    let re = re.as_pointer();
    let im = im.as_pointer();
    let mut result: ::libcc2rs::Complex<f32> =
        { ::libcc2rs::Complex::new(re.read(), im.read()) } * { ::libcc2rs::Complex::new(c, d) };
    re.write((result).re);
    im.write((result).im);
}
pub fn __cpp2rust_multiply_2(re: LvalueRef<f64>, im: LvalueRef<f64>, mut c: f64, mut d: f64) {
    let re = re.as_pointer();
    let im = im.as_pointer();
    let mut result: ::libcc2rs::Complex<f64> =
        { ::libcc2rs::Complex::new(re.read(), im.read()) } * { ::libcc2rs::Complex::new(c, d) };
    re.write((result).re);
    im.write((result).im);
}
pub fn __cpp2rust_divide_3(re: LvalueRef<f64>, im: LvalueRef<f64>, mut c: f64, mut d: f64) {
    let re = re.as_pointer();
    let im = im.as_pointer();
    let mut result: ::libcc2rs::Complex<f64> =
        { ::libcc2rs::Complex::new(re.read(), im.read()) } / { ::libcc2rs::Complex::new(c, d) };
    re.write((result).re);
    im.write((result).im);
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
        field!(this, re_).write(re.read());
        field!(this, im_).write(im.read());
    }
    pub fn real_4(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.const_cast();
        return field!(this, re_).read();
    }
    pub fn imag_5(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.const_cast();
        return field!(this, im_).read();
    }
    pub fn operator_mul_assign_16_float(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_float_>>,
    ) -> LvalueRef<std_complex_float_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            __cpp2rust_multiply_1(
                LvalueRef::bind(field_ptr!(this, re_)),
                LvalueRef::bind(field_ptr!(this, im_)),
                { std_complex_float_::real_4(LvalueRef::bind((other).clone())) },
                { std_complex_float_::imag_5(LvalueRef::bind((other).clone())) },
            )
        };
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
        field!(this, re_).write(re.read());
        field!(this, im_).write(im.read());
    }
    pub fn real_4(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, re_).read();
    }
    pub fn imag_5(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, im_).read();
    }
    pub fn real_6(this: LvalueRef<Self>, mut re: f64) {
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
            let __rhs = value.read();
            field!(this, re_).with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_14_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        let __rhs = { std_complex_double_::real_4(LvalueRef::bind((other).clone())) };
        {
            field!(this, re_).with_mut(|__v| *__v = *__v + __rhs)
        };
        let __rhs = { std_complex_double_::imag_5(LvalueRef::bind((other).clone())) };
        {
            field!(this, im_).with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign_15_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        let __rhs = { std_complex_double_::real_4(LvalueRef::bind((other).clone())) };
        {
            field!(this, re_).with_mut(|__v| *__v = *__v - __rhs)
        };
        let __rhs = { std_complex_double_::imag_5(LvalueRef::bind((other).clone())) };
        {
            field!(this, im_).with_mut(|__v| *__v = *__v - __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_mul_assign_16_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            __cpp2rust_multiply_2(
                LvalueRef::bind(field_ptr!(this, re_)),
                LvalueRef::bind(field_ptr!(this, im_)),
                { std_complex_double_::real_4(LvalueRef::bind((other).clone())) },
                { std_complex_double_::imag_5(LvalueRef::bind((other).clone())) },
            )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_div_assign_17_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            __cpp2rust_divide_3(
                LvalueRef::bind(field_ptr!(this, re_)),
                LvalueRef::bind(field_ptr!(this, im_)),
                { std_complex_double_::real_4(LvalueRef::bind((other).clone())) },
                { std_complex_double_::imag_5(LvalueRef::bind((other).clone())) },
            )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_add_4(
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
    return *result.borrow();
}
pub fn operator_add_5(
    a: LvalueRef<Const<f64>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let a = a.const_cast();
    let b = b.const_cast();
    object!(result, std_complex_double_, |result| {
        temporary!(__tmp_0: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_complex_double_::constructor_1(
            result.clone(),
            LvalueRef::bind((a).clone()),
            LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(0_f64)))),
        )
    });
    std_complex_double_::operator_add_assign_14_double(
        LvalueRef::bind(result.as_pointer()),
        LvalueRef::bind((b).clone()),
    );
    return *result.borrow();
}
pub fn operator_mul_6(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let a = a.const_cast();
    let b = b.const_cast();
    let result: Value<std_complex_double_> = Rc::new(RefCell::new(a.read()));
    std_complex_double_::operator_mul_assign_16_double(
        LvalueRef::bind(result.as_pointer()),
        LvalueRef::bind((b).clone()),
    );
    return *result.borrow();
}
pub fn operator_div_7(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let a = a.const_cast();
    let b = b.const_cast();
    let result: Value<std_complex_double_> = Rc::new(RefCell::new(a.read()));
    std_complex_double_::operator_div_assign_17_double(
        LvalueRef::bind(result.as_pointer()),
        LvalueRef::bind((b).clone()),
    );
    return *result.borrow();
}
pub fn operator_eq_8(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ { std_complex_double_::real_4(LvalueRef::bind((a).clone())) } } == {
        { std_complex_double_::real_4(LvalueRef::bind((b).clone())) }
    }) && ({ { std_complex_double_::imag_5(LvalueRef::bind((a).clone())) } } == {
        { std_complex_double_::imag_5(LvalueRef::bind((b).clone())) }
    });
}
pub fn operator_ne_9(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ operator_eq_8(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn operator_shl_10(
    os: LvalueRef<Stream>,
    value: LvalueRef<Const<std_complex_double_>>,
) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    let value = value.const_cast();
    if (*os.upgrade().deref()).width() == 0_i64 {
        return LvalueRef::bind({
            match (
                {
                    match (
                        {
                            os.with_mut(|__v: &mut Stream| __v.put('(' as i8));
                            (os).clone()
                        },
                        { { std_complex_double_::real_4(LvalueRef::bind((value).clone())) } },
                    ) {
                        (__tmp_2, mut __tmp_3) => {
                            __tmp_2.with_mut(|__v: &mut Stream| __v.put(__tmp_3));
                        }
                    };
                    {
                        os.with_mut(|__v: &mut Stream| __v.put(',' as i8));
                        (os).clone()
                    }
                },
                { { std_complex_double_::imag_5(LvalueRef::bind((value).clone())) } },
            ) {
                (__tmp_1, mut __tmp_4) => {
                    __tmp_1.with_mut(|__v: &mut Stream| __v.put(__tmp_4));
                }
            };
            {
                os.with_mut(|__v: &mut Stream| __v.put(')' as i8));
                (os).clone()
            }
        });
    }
    let str: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
    let _dtor_str = DestroyGuard::new(&str);
    {
        let mut __tmp_5 = { (*os.upgrade().deref()).flags() };
        (*str.borrow_mut()).set_flags(__tmp_5, !0)
    };
    {
        let mut __tmp_6 = { (*os.upgrade().deref()).precision() };
        (*str.borrow_mut()).set_precision(__tmp_6)
    };
    {
        match (
            {
                match (
                    {
                        (*str.borrow_mut()).put('(' as i8);
                        str.as_pointer()
                    },
                    { { std_complex_double_::real_4(LvalueRef::bind((value).clone())) } },
                ) {
                    (__tmp_8, mut __tmp_9) => {
                        __tmp_8.with_mut(|__v: &mut Stream| __v.put(__tmp_9));
                    }
                };
                {
                    (*str.borrow_mut()).put(',' as i8);
                    str.as_pointer()
                }
            },
            { { std_complex_double_::imag_5(LvalueRef::bind((value).clone())) } },
        ) {
            (__tmp_7, mut __tmp_10) => {
                __tmp_7.with_mut(|__v: &mut Stream| __v.put(__tmp_10));
            }
        };
        {
            (*str.borrow_mut()).put(')' as i8);
        }
    };
    return LvalueRef::bind({
        let mut __tmp_11 = { bytes_to_string((*str.borrow()).contents().to_vec()) };
        os.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_11)));
        (os).clone()
    });
}
pub fn __cpp2rust_abs_11(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.const_cast();
    return libcc2rs::c_cabs(::libcc2rs::Complex::new(
        { std_complex_double_::real_4(LvalueRef::bind((value).clone())) },
        { std_complex_double_::imag_5(LvalueRef::bind((value).clone())) },
    ));
}
pub fn __cpp2rust_arg_12(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.const_cast();
    return libcc2rs::c_carg(::libcc2rs::Complex::new(
        { std_complex_double_::real_4(LvalueRef::bind((value).clone())) },
        { std_complex_double_::imag_5(LvalueRef::bind((value).clone())) },
    ));
}
pub fn __cpp2rust_exp_13(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.const_cast();
    let result: Value<::libcc2rs::Complex<f64>> =
        Rc::new(RefCell::new(libcc2rs::c_cexp(::libcc2rs::Complex::new(
            { std_complex_double_::real_4(LvalueRef::bind((value).clone())) },
            { std_complex_double_::imag_5(LvalueRef::bind((value).clone())) },
        ))));
    return {
        let __v: Value<std_complex_double_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_complex_double_::constructor_1(
            __v.as_pointer(),
            LvalueRef::bind(field_ptr!(result.as_pointer(), re)),
            LvalueRef::bind(field_ptr!(result.as_pointer(), im)),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn exp_14(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.const_cast();
    return { __cpp2rust_exp_13(LvalueRef::bind((value).clone())) };
}
pub fn __cpp2rust_sqrt_15(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.const_cast();
    let result: Value<::libcc2rs::Complex<f64>> =
        Rc::new(RefCell::new(libcc2rs::c_csqrt(::libcc2rs::Complex::new(
            { std_complex_double_::real_4(LvalueRef::bind((value).clone())) },
            { std_complex_double_::imag_5(LvalueRef::bind((value).clone())) },
        ))));
    return {
        let __v: Value<std_complex_double_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_complex_double_::constructor_1(
            __v.as_pointer(),
            LvalueRef::bind(field_ptr!(result.as_pointer(), re)),
            LvalueRef::bind(field_ptr!(result.as_pointer(), im)),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn sqrt_16(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.const_cast();
    return { __cpp2rust_sqrt_15(LvalueRef::bind((value).clone())) };
}
pub fn abs_17(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.const_cast();
    return { __cpp2rust_abs_11(LvalueRef::bind((value).clone())) };
}
pub fn arg_18(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.const_cast();
    return { __cpp2rust_arg_12(LvalueRef::bind((value).clone())) };
}
pub fn norm_19(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.const_cast();
    let mut re: f64 = { std_complex_double_::real_4(LvalueRef::bind((value).clone())) };
    let mut im: f64 = { std_complex_double_::imag_5(LvalueRef::bind((value).clone())) };
    return (re * re) + (im * im);
}
pub fn conj_20(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.const_cast();
    return {
        temporary!(__tmp_12: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_complex_double_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_complex_double_::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_12 = Rc::new(RefCell::new({
                        std_complex_double_::real_4(LvalueRef::bind((value).clone()))
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_13 = Rc::new(RefCell::new(
                        -({ std_complex_double_::imag_5(LvalueRef::bind((value).clone()),) })
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn polar_21(rho: LvalueRef<Const<f64>>, theta: LvalueRef<Const<f64>>) -> std_complex_double_ {
    let rho = rho.const_cast();
    let theta = theta.const_cast();
    return {
        temporary!(__tmp_14: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_complex_double_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_complex_double_::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_14 = Rc::new(RefCell::new({ rho.read() } * { (theta.read()).cos() }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_15 = Rc::new(RefCell::new({ rho.read() } * { (theta.read()).sin() }))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn __cpp2rust_power_22(x: std_complex_double_, mut n: u32) -> std_complex_double_ {
    let x: Value<std_complex_double_> = Rc::new(RefCell::new(x));
    object!(result, std_complex_double_, |result| {
        temporary!(__tmp_16: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if (n).wrapping_rem(2_u32) != 0_u32 {
            (result.clone()).write(*x.borrow());
        } else {
            std_complex_double_::constructor_1(
                result.clone(),
                LvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(1_f64)))),
                LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(0_f64)))),
            );
        }
    });
    'loop_: while ({
        n = { (n).wrapping_div(2_u32) };
        n
    }) != 0_u32
    {
        std_complex_double_::operator_mul_assign_16_double(
            LvalueRef::bind(x.as_pointer()),
            LvalueRef::bind(x.as_pointer()),
        );
        if (n).wrapping_rem(2_u32) != 0_u32 {
            std_complex_double_::operator_mul_assign_16_double(
                LvalueRef::bind(result.as_pointer()),
                LvalueRef::bind(x.as_pointer()),
            );
        }
    }
    return *result.borrow();
}
pub fn pow_23(x: LvalueRef<Const<std_complex_double_>>, mut n: i32) -> std_complex_double_ {
    let x = x.const_cast();
    return {
        temporary!(__tmp_19: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<std_complex_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<std_complex_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if n < 0 {
            {
                temporary!(
                    __tmp_18,
                    std_complex_double_::constructor_1(
                        __tmp_18.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(1_f64)))),
                        LvalueRef::bind(temporary!(__tmp_20 = Rc::new(RefCell::new(0_f64))))
                    )
                );
                temporary!(
                    __tmp_21 = Rc::new(RefCell::new({
                        __cpp2rust_power_22(x.read(), (n as u32).wrapping_neg())
                    }))
                );
                operator_div_7(
                    LvalueRef::bind(__tmp_18.as_pointer()),
                    LvalueRef::bind(__tmp_21.as_pointer()),
                )
            }
        } else {
            { __cpp2rust_power_22(x.read(), n as u32) }
        }
    };
}
pub fn operator_literal_i_24(mut value: u64) -> std_complex_double_ {
    return {
        temporary!(__tmp_22: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_complex_double_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_complex_double_::constructor_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(0_f64)))),
                LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(value as f64)))),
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
    object!(a, std_complex_double_, |a| {
        temporary!(__tmp_24: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_complex_double_::constructor_1(
            a.clone(),
            LvalueRef::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(1_f64)))),
            LvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(2_f64)))),
        )
    });
    object!(b, std_complex_double_, |b| {
        temporary!(__tmp_26: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_complex_double_::constructor_1(
            b.clone(),
            LvalueRef::bind(temporary!(__tmp_26 = Rc::new(RefCell::new(3_f64)))),
            LvalueRef::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(-1_i32 as f64)))),
        )
    });
    let c: Value<std_complex_double_> = Rc::new(RefCell::new({
        temporary!(__tmp_28: Value<std_complex_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_28 = Rc::new(RefCell::new({
                    operator_mul_6(
                        LvalueRef::bind(a.as_pointer()),
                        LvalueRef::bind(b.as_pointer()),
                    )
                }))
            );
            temporary!(__tmp_29 = Rc::new(RefCell::new(2_f64)));
            operator_add_4(
                LvalueRef::bind(__tmp_28.as_pointer()),
                LvalueRef::bind(__tmp_29.as_pointer()),
            )
        }
    }));
    printf!(
        b"%g %g\n",
        { std_complex_double_::real_4(LvalueRef::bind(c.as_pointer()),) },
        { std_complex_double_::imag_5(LvalueRef::bind(c.as_pointer()),) }
    );
    std_complex_double_::operator_div_assign_17_double(
        LvalueRef::bind(c.as_pointer()),
        LvalueRef::bind(b.as_pointer()),
    );
    std_complex_double_::operator_sub_assign_15_double(
        LvalueRef::bind(c.as_pointer()),
        LvalueRef::bind(a.as_pointer()),
    );
    printf!(
        b"%g %g\n",
        { std_complex_double_::real_4(LvalueRef::bind(c.as_pointer()),) },
        { std_complex_double_::imag_5(LvalueRef::bind(c.as_pointer()),) }
    );
    printf!(
        b"%g %g %g\n",
        { abs_17(LvalueRef::bind(a.as_pointer()),) },
        { arg_18(LvalueRef::bind(a.as_pointer()),) },
        { norm_19(LvalueRef::bind(a.as_pointer()),) }
    );
    let e: Value<std_complex_double_> = Rc::new(RefCell::new({
        temporary!(__tmp_31: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<std_complex_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_30,
                std_complex_double_::constructor_1(
                    __tmp_30.as_pointer(),
                    LvalueRef::bind(temporary!(__tmp_31 = Rc::new(RefCell::new(0_f64)))),
                    LvalueRef::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(1_f64))))
                )
            );
            exp_14(LvalueRef::bind(__tmp_30.as_pointer()))
        }
    }));
    printf!(
        b"%.4f %.4f\n",
        { std_complex_double_::real_4(LvalueRef::bind(e.as_pointer()),) },
        { std_complex_double_::imag_5(LvalueRef::bind(e.as_pointer()),) }
    );
    let p: Value<std_complex_double_> = Rc::new(RefCell::new({
        temporary!(__tmp_33: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_33 = Rc::new(RefCell::new(2_f64)));
            temporary!(__tmp_34 = Rc::new(RefCell::new(0.5_f64)));
            polar_21(
                LvalueRef::bind(__tmp_33.as_pointer()),
                LvalueRef::bind(__tmp_34.as_pointer()),
            )
        }
    }));
    printf!(
        b"%.4f %.4f\n",
        { std_complex_double_::real_4(LvalueRef::bind(p.as_pointer()),) },
        { std_complex_double_::imag_5(LvalueRef::bind(p.as_pointer()),) }
    );
    {
        temporary!(__tmp_37: Value<std_complex_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (({
            let _os: Ptr<Stream> = match (({
                operator_shl_10(
                    LvalueRef::bind(libcc2rs::cout()),
                    LvalueRef::bind(a.as_pointer()),
                )
            })
            .as_pointer(),)
            {
                (__tmp_36,) => {
                    __tmp_36.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    (__tmp_36).clone()
                }
            };
            temporary!(
                __tmp_37 = Rc::new(RefCell::new({ conj_20(LvalueRef::bind(b.as_pointer()),) }))
            );
            operator_shl_10(LvalueRef::bind(_os), LvalueRef::bind(__tmp_37.as_pointer()))
        })
        .as_pointer(),)
        {
            (__tmp_35,) => {
                __tmp_35.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    printf!(
        b"%d %d\n",
        ({
            operator_eq_8(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i32,
        ({
            operator_ne_9(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i32
    );
    object!(f, std_complex_float_, |f| {
        temporary!(__tmp_38: Value<f32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<f32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_complex_float_::constructor_1(
            f.clone(),
            LvalueRef::bind(temporary!(__tmp_38 = Rc::new(RefCell::new(2_f32)))),
            LvalueRef::bind(temporary!(__tmp_39 = Rc::new(RefCell::new(0_f32)))),
        )
    });
    {
        temporary!(__tmp_41: Value<f32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<f32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<std_complex_float_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_40,
                std_complex_float_::constructor_1(
                    __tmp_40.as_pointer(),
                    LvalueRef::bind(temporary!(__tmp_41 = Rc::new(RefCell::new(0_f32)))),
                    LvalueRef::bind(temporary!(__tmp_42 = Rc::new(RefCell::new(1_f32))))
                )
            );
            std_complex_float_::operator_mul_assign_16_float(
                LvalueRef::bind(f.as_pointer()),
                LvalueRef::bind(__tmp_40.as_pointer()),
            )
        }
    };
    printf!(
        b"%g %g\n",
        ({ std_complex_float_::real_4(LvalueRef::bind(f.as_pointer()),) }) as f64,
        -({ std_complex_float_::imag_5(LvalueRef::bind(f.as_pointer()),) }) as f64
    );
    let l: Value<std_complex_double_> = Rc::new(RefCell::new({
        temporary!(__tmp_43: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<std_complex_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_43 = Rc::new(RefCell::new(3_f64)));
            temporary!(__tmp_44 = Rc::new(RefCell::new({ operator_literal_i_24(4_u64,) })));
            operator_add_5(
                LvalueRef::bind(__tmp_43.as_pointer()),
                LvalueRef::bind(__tmp_44.as_pointer()),
            )
        }
    }));
    {
        temporary!(__tmp_45: Value<std_complex_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%g %g\n", { abs_17(LvalueRef::bind(l.as_pointer()),) }, {
            std_complex_double_::real_4(LvalueRef::bind(temporary!(
                __tmp_45 = Rc::new(RefCell::new({ sqrt_16(LvalueRef::bind(l.as_pointer()),) }))
            )))
        })
    };
    {
        std_complex_double_::real_6(LvalueRef::bind(a.as_pointer()), 9_f64)
    };
    {
        temporary!(__tmp_46: Value<std_complex_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%g\n", {
            std_complex_double_::real_4(LvalueRef::bind(temporary!(
                __tmp_46 = Rc::new(RefCell::new({
                    pow_23(LvalueRef::bind(a.as_pointer()), 2)
                }))
            )))
        })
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
