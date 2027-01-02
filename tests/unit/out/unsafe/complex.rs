#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub unsafe fn __cpp2rust_multiply_1(
    re: LvalueRef<f32>,
    im: LvalueRef<f32>,
    mut c: f32,
    mut d: f32,
) {
    let re = re.as_ptr() as *mut f32;
    let im = im.as_ptr() as *mut f32;
    let result: ::libcc2rs::Complex<f32> =
        (::libcc2rs::Complex::new(*re, *im)) * (::libcc2rs::Complex::new(c, d));
    (*re) = (result).re;
    (*im) = (result).im;
}
pub unsafe fn __cpp2rust_multiply_2(
    re: LvalueRef<f64>,
    im: LvalueRef<f64>,
    mut c: f64,
    mut d: f64,
) {
    let re = re.as_ptr() as *mut f64;
    let im = im.as_ptr() as *mut f64;
    let result: ::libcc2rs::Complex<f64> =
        (::libcc2rs::Complex::new(*re, *im)) * (::libcc2rs::Complex::new(c, d));
    (*re) = (result).re;
    (*im) = (result).im;
}
pub unsafe fn __cpp2rust_divide_3(re: LvalueRef<f64>, im: LvalueRef<f64>, mut c: f64, mut d: f64) {
    let re = re.as_ptr() as *mut f64;
    let im = im.as_ptr() as *mut f64;
    let result: ::libcc2rs::Complex<f64> =
        (::libcc2rs::Complex::new(*re, *im)) / (::libcc2rs::Complex::new(c, d));
    (*re) = (result).re;
    (*im) = (result).im;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_complex_float_ {
    re_: f32,
    im_: f32,
}
impl std_complex_float_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        re: LvalueRef<Const<f32>>,
        im: LvalueRef<Const<f32>>,
    ) {
        let re = re.as_ptr() as *const f32;
        let im = im.as_ptr() as *const f32;
        (&raw mut (*this).re_).write(*re);
        (&raw mut (*this).im_).write(*im);
    }
    pub unsafe fn real_4(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.as_ptr() as *const std_complex_float_;
        return (*this).re_;
    }
    pub unsafe fn imag_5(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.as_ptr() as *const std_complex_float_;
        return (*this).im_;
    }
    pub unsafe fn operator_mul_assign_16_float(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_float_>>,
    ) -> LvalueRef<std_complex_float_> {
        let this = this.as_ptr() as *mut std_complex_float_;
        let other = other.as_ptr() as *const std_complex_float_;
        {
            let _re: *mut f32 = &mut (*this).re_;
            let _im: *mut f32 = &mut (*this).im_;
            let _c: f32 = std_complex_float_::real_4(LvalueRef::bind(&raw const (*other)));
            let _d: f32 = std_complex_float_::imag_5(LvalueRef::bind(&raw const (*other)));
            __cpp2rust_multiply_1(LvalueRef::bind(_re), LvalueRef::bind(_im), _c, _d)
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_complex_double_ {
    re_: f64,
    im_: f64,
}
impl std_complex_double_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        re: LvalueRef<Const<f64>>,
        im: LvalueRef<Const<f64>>,
    ) {
        let re = re.as_ptr() as *const f64;
        let im = im.as_ptr() as *const f64;
        (&raw mut (*this).re_).write(*re);
        (&raw mut (*this).im_).write(*im);
    }
    pub unsafe fn real_4(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_complex_double_;
        return (*this).re_;
    }
    pub unsafe fn imag_5(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const std_complex_double_;
        return (*this).im_;
    }
    pub unsafe fn real_6(this: LvalueRef<Self>, mut re: f64) {
        let this = this.as_ptr() as *mut std_complex_double_;
        (*this).re_ = re;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<f64>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_ptr() as *mut std_complex_double_;
        let value = value.as_ptr() as *const f64;
        (*this).re_ += *value;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_14_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_ptr() as *mut std_complex_double_;
        let other = other.as_ptr() as *const std_complex_double_;
        (*this).re_ += std_complex_double_::real_4(LvalueRef::bind(&raw const (*other)));
        (*this).im_ += std_complex_double_::imag_5(LvalueRef::bind(&raw const (*other)));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign_15_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_ptr() as *mut std_complex_double_;
        let other = other.as_ptr() as *const std_complex_double_;
        (*this).re_ -= std_complex_double_::real_4(LvalueRef::bind(&raw const (*other)));
        (*this).im_ -= std_complex_double_::imag_5(LvalueRef::bind(&raw const (*other)));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_mul_assign_16_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_ptr() as *mut std_complex_double_;
        let other = other.as_ptr() as *const std_complex_double_;
        {
            let _re: *mut f64 = &mut (*this).re_;
            let _im: *mut f64 = &mut (*this).im_;
            let _c: f64 = std_complex_double_::real_4(LvalueRef::bind(&raw const (*other)));
            let _d: f64 = std_complex_double_::imag_5(LvalueRef::bind(&raw const (*other)));
            __cpp2rust_multiply_2(LvalueRef::bind(_re), LvalueRef::bind(_im), _c, _d)
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_div_assign_17_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = this.as_ptr() as *mut std_complex_double_;
        let other = other.as_ptr() as *const std_complex_double_;
        {
            let _re: *mut f64 = &mut (*this).re_;
            let _im: *mut f64 = &mut (*this).im_;
            let _c: f64 = std_complex_double_::real_4(LvalueRef::bind(&raw const (*other)));
            let _d: f64 = std_complex_double_::imag_5(LvalueRef::bind(&raw const (*other)));
            __cpp2rust_divide_3(LvalueRef::bind(_re), LvalueRef::bind(_im), _c, _d)
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_add_4(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<f64>>,
) -> std_complex_double_ {
    let a = a.as_ptr() as *const std_complex_double_;
    let b = b.as_ptr() as *const f64;
    let mut result: std_complex_double_ = *a;
    std_complex_double_::operator_add_assign(LvalueRef::bind(&raw mut result), LvalueRef::bind(b));
    return result;
}
pub unsafe fn operator_add_5(
    a: LvalueRef<Const<f64>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let a = a.as_ptr() as *const f64;
    let b = b.as_ptr() as *const std_complex_double_;
    object!(result, std_complex_double_, |result| {
        temporary!(__tmp_0: f64 = ZeroInitialization::zero_init());
        std_complex_double_::constructor_1(
            result,
            LvalueRef::bind(a),
            LvalueRef::bind(temporary!(__tmp_0 = 0_f64)),
        )
    });
    std_complex_double_::operator_add_assign_14_double(
        LvalueRef::bind(&raw mut result),
        LvalueRef::bind(b),
    );
    return result;
}
pub unsafe fn operator_mul_6(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let a = a.as_ptr() as *const std_complex_double_;
    let b = b.as_ptr() as *const std_complex_double_;
    let mut result: std_complex_double_ = *a;
    std_complex_double_::operator_mul_assign_16_double(
        LvalueRef::bind(&raw mut result),
        LvalueRef::bind(b),
    );
    return result;
}
pub unsafe fn operator_div_7(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let a = a.as_ptr() as *const std_complex_double_;
    let b = b.as_ptr() as *const std_complex_double_;
    let mut result: std_complex_double_ = *a;
    std_complex_double_::operator_div_assign_17_double(
        LvalueRef::bind(&raw mut result),
        LvalueRef::bind(b),
    );
    return result;
}
pub unsafe fn operator_eq_8(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> bool {
    let a = a.as_ptr() as *const std_complex_double_;
    let b = b.as_ptr() as *const std_complex_double_;
    return ((std_complex_double_::real_4(LvalueRef::bind(&raw const (*a))))
        == (std_complex_double_::real_4(LvalueRef::bind(&raw const (*b)))))
        && ((std_complex_double_::imag_5(LvalueRef::bind(&raw const (*a))))
            == (std_complex_double_::imag_5(LvalueRef::bind(&raw const (*b)))));
}
pub unsafe fn operator_ne_9(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> bool {
    let a = a.as_ptr() as *const std_complex_double_;
    let b = b.as_ptr() as *const std_complex_double_;
    return !({
        let _a: *const std_complex_double_ = a;
        operator_eq_8(LvalueRef::bind(_a), LvalueRef::bind(b))
    });
}
pub unsafe fn operator_shl_10(
    os: LvalueRef<Stream>,
    value: LvalueRef<Const<std_complex_double_>>,
) -> LvalueRef<Stream> {
    let os = os.as_ptr() as *mut Stream;
    let value = value.as_ptr() as *const std_complex_double_;
    if ((*os).width()) == (0_i64) {
        return LvalueRef::bind(
            &mut (*match (match ({
                match ({
                    (*os).put('(' as libc::c_char);
                    &raw mut (*os)
                } as *mut Stream,)
                {
                    (__tmp_3,) => {
                        (*__tmp_3).put(std_complex_double_::real_4(LvalueRef::bind(
                            &raw const (*value),
                        )));
                    }
                };
                {
                    (*os).put(',' as libc::c_char);
                    &raw mut (*os)
                }
            } as *mut Stream,)
            {
                (__tmp_2,) => {
                    (*__tmp_2).put(std_complex_double_::imag_5(LvalueRef::bind(
                        &raw const (*value),
                    )));
                    &raw mut (*__tmp_2)
                }
            } as *mut Stream,)
            {
                (__tmp_1,) => {
                    (*__tmp_1).put(')' as libc::c_char);
                    &mut (*__tmp_1)
                }
            }),
        );
    }
    let mut str: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
    let _dtor_str = DestroyGuard::new(&raw mut str);
    (str).set_flags((*os).flags(), !0);
    (str).set_precision((*os).precision());
    {
        match ({
            match ({
                (str).put('(' as libc::c_char);
                &raw mut (str)
            } as *mut Stream,)
            {
                (__tmp_5,) => {
                    (*__tmp_5).put(std_complex_double_::real_4(LvalueRef::bind(
                        &raw const (*value),
                    )));
                }
            };
            {
                (str).put(',' as libc::c_char);
                &raw mut (str)
            }
        } as *mut Stream,)
        {
            (__tmp_4,) => {
                (*__tmp_4).put(std_complex_double_::imag_5(LvalueRef::bind(
                    &raw const (*value),
                )));
            }
        };
        {
            (str).put(')' as libc::c_char);
        }
    };
    return LvalueRef::bind({
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*os).put_str(&string_bytes(
                &(*temporary!(__tmp_6 = bytes_to_string((str).contents().to_vec()))),
            ));
            &mut (*os)
        })
    });
}
pub unsafe fn __cpp2rust_abs_11(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.as_ptr() as *const std_complex_double_;
    return libcc2rs::c_cabs(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
}
pub unsafe fn __cpp2rust_arg_12(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.as_ptr() as *const std_complex_double_;
    return libcc2rs::c_carg(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
}
pub unsafe fn __cpp2rust_exp_13(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_cexp(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn exp_14(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_exp_13(LvalueRef::bind(value));
}
pub unsafe fn __cpp2rust_sqrt_15(
    value: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    let result: ::libcc2rs::Complex<f64> = libcc2rs::c_csqrt(::libcc2rs::Complex::new(
        std_complex_double_::real_4(LvalueRef::bind(&raw const (*value))),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value))),
    ));
    return {
        let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
        std_complex_double_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(&(result).re),
            LvalueRef::bind(&(result).im),
        );
        __v
    };
}
pub unsafe fn sqrt_16(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_sqrt_15(LvalueRef::bind(value));
}
pub unsafe fn abs_17(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_abs_11(LvalueRef::bind(value));
}
pub unsafe fn arg_18(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.as_ptr() as *const std_complex_double_;
    return __cpp2rust_arg_12(LvalueRef::bind(value));
}
pub unsafe fn norm_19(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = value.as_ptr() as *const std_complex_double_;
    let re: f64 = std_complex_double_::real_4(LvalueRef::bind(&raw const (*value)));
    let im: f64 = std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value)));
    return ((re) * (re)) + ((im) * (im));
}
pub unsafe fn conj_20(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = value.as_ptr() as *const std_complex_double_;
    return {
        temporary!(__tmp_7: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_8: f64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
            std_complex_double_::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_7 = std_complex_double_::real_4(LvalueRef::bind(&raw const (*value)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_8 = -std_complex_double_::imag_5(LvalueRef::bind(&raw const (*value)),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn polar_21(
    rho: LvalueRef<Const<f64>>,
    theta: LvalueRef<Const<f64>>,
) -> std_complex_double_ {
    let rho = rho.as_ptr() as *const f64;
    let theta = theta.as_ptr() as *const f64;
    return {
        temporary!(__tmp_9: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_10: f64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
            std_complex_double_::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_9 = (*rho) * ((*theta).cos()))),
                LvalueRef::bind(temporary!(__tmp_10 = (*rho) * ((*theta).sin()))),
            );
            __v
        }
    };
}
pub unsafe fn __cpp2rust_power_22(mut x: std_complex_double_, mut n: u32) -> std_complex_double_ {
    object!(result, std_complex_double_, |result| {
        temporary!(__tmp_11: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_12: f64 = ZeroInitialization::zero_init());
        if ((n).wrapping_rem(2_u32)) != (0_u32) {
            (result).write(x);
        } else {
            std_complex_double_::constructor_1(
                result,
                LvalueRef::bind(temporary!(__tmp_11 = 1_f64)),
                LvalueRef::bind(temporary!(__tmp_12 = 0_f64)),
            );
        }
    });
    'loop_: while ({
        n = (n).wrapping_div(2_u32);
        n
    }) != (0_u32)
    {
        {
            let _other: *const std_complex_double_ = &x;
            std_complex_double_::operator_mul_assign_16_double(
                LvalueRef::bind(&raw mut x),
                LvalueRef::bind(_other),
            )
        };
        if ((n).wrapping_rem(2_u32)) != (0_u32) {
            std_complex_double_::operator_mul_assign_16_double(
                LvalueRef::bind(&raw mut result),
                LvalueRef::bind(&x),
            );
        }
    }
    return result;
}
pub unsafe fn pow_23(x: LvalueRef<Const<std_complex_double_>>, mut n: i32) -> std_complex_double_ {
    let x = x.as_ptr() as *const std_complex_double_;
    return {
        temporary!(__tmp_14: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_15: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_13: std_complex_double_ = ZeroInitialization::zero_init());
        temporary!(__tmp_16: std_complex_double_ = ZeroInitialization::zero_init());
        if (n) < (0) {
            {
                temporary!(
                    __tmp_13,
                    std_complex_double_::constructor_1(
                        &raw mut __tmp_13,
                        LvalueRef::bind(temporary!(__tmp_14 = 1_f64)),
                        LvalueRef::bind(temporary!(__tmp_15 = 0_f64))
                    )
                );
                temporary!(__tmp_16 = __cpp2rust_power_22(*x, (n as u32).wrapping_neg(),));
                operator_div_7(
                    LvalueRef::bind(&mut __tmp_13),
                    LvalueRef::bind(&mut __tmp_16),
                )
            }
        } else {
            __cpp2rust_power_22(*x, n as u32)
        }
    };
}
pub unsafe fn operator_literal_i_24(mut value: u64) -> std_complex_double_ {
    return {
        temporary!(__tmp_17: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_18: f64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
            std_complex_double_::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_17 = 0_f64)),
                LvalueRef::bind(temporary!(__tmp_18 = value as f64)),
            );
            __v
        }
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, std_complex_double_, |a| {
        temporary!(__tmp_19: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_20: f64 = ZeroInitialization::zero_init());
        std_complex_double_::constructor_1(
            a,
            LvalueRef::bind(temporary!(__tmp_19 = 1_f64)),
            LvalueRef::bind(temporary!(__tmp_20 = 2_f64)),
        )
    });
    object!(b, std_complex_double_, |b| {
        temporary!(__tmp_21: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_22: f64 = ZeroInitialization::zero_init());
        std_complex_double_::constructor_1(
            b,
            LvalueRef::bind(temporary!(__tmp_21 = 3_f64)),
            LvalueRef::bind(temporary!(__tmp_22 = -1_i32 as f64)),
        )
    });
    let mut c: std_complex_double_ = {
        temporary!(__tmp_23: std_complex_double_ = ZeroInitialization::zero_init());
        temporary!(__tmp_24: f64 = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_23 = {
                    let _a: *const std_complex_double_ = &a;
                    operator_mul_6(LvalueRef::bind(_a), LvalueRef::bind(&b))
                }
            );
            temporary!(__tmp_24 = 2_f64);
            operator_add_4(
                LvalueRef::bind(&mut __tmp_23),
                LvalueRef::bind(&mut __tmp_24),
            )
        }
    };
    libc::printf(
        c"%g %g\n".as_ptr() as *const libc::c_char,
        std_complex_double_::real_4(LvalueRef::bind(&raw const c)),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const c)),
    );
    std_complex_double_::operator_div_assign_17_double(
        LvalueRef::bind(&raw mut c),
        LvalueRef::bind(&b),
    );
    std_complex_double_::operator_sub_assign_15_double(
        LvalueRef::bind(&raw mut c),
        LvalueRef::bind(&a),
    );
    libc::printf(
        c"%g %g\n".as_ptr() as *const libc::c_char,
        std_complex_double_::real_4(LvalueRef::bind(&raw const c)),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const c)),
    );
    libc::printf(
        c"%g %g %g\n".as_ptr() as *const libc::c_char,
        abs_17(LvalueRef::bind(&a)),
        arg_18(LvalueRef::bind(&a)),
        norm_19(LvalueRef::bind(&a)),
    );
    let mut e: std_complex_double_ = {
        temporary!(__tmp_26: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_27: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_25: std_complex_double_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_25,
                std_complex_double_::constructor_1(
                    &raw mut __tmp_25,
                    LvalueRef::bind(temporary!(__tmp_26 = 0_f64)),
                    LvalueRef::bind(temporary!(__tmp_27 = 1_f64))
                )
            );
            exp_14(LvalueRef::bind(&mut __tmp_25))
        }
    };
    libc::printf(
        c"%.4f %.4f\n".as_ptr() as *const libc::c_char,
        std_complex_double_::real_4(LvalueRef::bind(&raw const e)),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const e)),
    );
    let mut p: std_complex_double_ = {
        temporary!(__tmp_28: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_29: f64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_28 = 2_f64);
            temporary!(__tmp_29 = 0.5_f64);
            polar_21(
                LvalueRef::bind(&mut __tmp_28),
                LvalueRef::bind(&mut __tmp_29),
            )
        }
    };
    libc::printf(
        c"%.4f %.4f\n".as_ptr() as *const libc::c_char,
        std_complex_double_::real_4(LvalueRef::bind(&raw const p)),
        std_complex_double_::imag_5(LvalueRef::bind(&raw const p)),
    );
    {
        temporary!(__tmp_32: std_complex_double_ = ZeroInitialization::zero_init());
        match ((({
            let _os: *mut Stream = &mut (*match ((({
                let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                operator_shl_10(LvalueRef::bind(_os), LvalueRef::bind(&a))
            })
            .as_ptr() as *mut Stream)
                as *mut Stream,)
            {
                (__tmp_31,) => {
                    (*__tmp_31).put(' ' as libc::c_char);
                    &mut (*__tmp_31)
                }
            });
            temporary!(__tmp_32 = conj_20(LvalueRef::bind(&b),));
            operator_shl_10(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_32))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_30,) => {
                (*__tmp_30).put('\n' as libc::c_char);
            }
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ({
            let _a: *const std_complex_double_ = &a;
            operator_eq_8(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) as i32,
        ({
            let _a: *const std_complex_double_ = &a;
            operator_ne_9(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) as i32,
    );
    object!(f, std_complex_float_, |f| {
        temporary!(__tmp_33: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_34: f32 = ZeroInitialization::zero_init());
        std_complex_float_::constructor_1(
            f,
            LvalueRef::bind(temporary!(__tmp_33 = 2_f32)),
            LvalueRef::bind(temporary!(__tmp_34 = 0_f32)),
        )
    });
    {
        temporary!(__tmp_36: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_37: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_35: std_complex_float_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_35,
                std_complex_float_::constructor_1(
                    &raw mut __tmp_35,
                    LvalueRef::bind(temporary!(__tmp_36 = 0_f32)),
                    LvalueRef::bind(temporary!(__tmp_37 = 1_f32))
                )
            );
            std_complex_float_::operator_mul_assign_16_float(
                LvalueRef::bind(&raw mut f),
                LvalueRef::bind(&mut __tmp_35),
            )
        }
    };
    libc::printf(
        c"%g %g\n".as_ptr() as *const libc::c_char,
        std_complex_float_::real_4(LvalueRef::bind(&raw const f)) as f64,
        -std_complex_float_::imag_5(LvalueRef::bind(&raw const f)) as f64,
    );
    let mut l: std_complex_double_ = {
        temporary!(__tmp_38: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_39: std_complex_double_ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_38 = 3_f64);
            temporary!(__tmp_39 = operator_literal_i_24(4_u64,));
            operator_add_5(
                LvalueRef::bind(&mut __tmp_38),
                LvalueRef::bind(&mut __tmp_39),
            )
        }
    };
    {
        temporary!(__tmp_40: std_complex_double_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%g %g\n".as_ptr() as *const libc::c_char,
            abs_17(LvalueRef::bind(&l)),
            std_complex_double_::real_4(LvalueRef::bind(
                &(*(temporary!(__tmp_40 = sqrt_16(LvalueRef::bind(&l),)))),
            )),
        )
    };
    std_complex_double_::real_6(LvalueRef::bind(&raw mut a), 9_f64);
    {
        temporary!(__tmp_41: std_complex_double_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%g\n".as_ptr() as *const libc::c_char,
            std_complex_double_::real_4(LvalueRef::bind(
                &(*(temporary!(__tmp_41 = pow_23(LvalueRef::bind(&a), 2,)))),
            )),
        )
    };
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
