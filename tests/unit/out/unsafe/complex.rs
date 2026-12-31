#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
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
        let re = (re.as_ptr() as *const f32);
        let im = (im.as_ptr() as *const f32);
        (&raw mut (*this).re_).write((*re));
        (&raw mut (*this).im_).write((*im));
    }
    pub unsafe fn real_3(this: LvalueRef<Const<Self>>) -> f32 {
        let this = (this.as_ptr() as *const std_complex_float_);
        return (*this).re_;
    }
    pub unsafe fn imag_4(this: LvalueRef<Const<Self>>) -> f32 {
        let this = (this.as_ptr() as *const std_complex_float_);
        return (*this).im_;
    }
    pub unsafe fn operator_mul_assign_15_float(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_float_>>,
    ) -> LvalueRef<std_complex_float_> {
        let this = (this.as_ptr() as *mut std_complex_float_);
        let other = (other.as_ptr() as *const std_complex_float_);
        let c: f32 = std_complex_float_::real_3(LvalueRef::bind(&raw const (*other)));
        let d: f32 = std_complex_float_::imag_4(LvalueRef::bind(&raw const (*other)));
        let re: f32 = ((((*this).re_) * (c)) - (((*this).im_) * (d)));
        (*this).im_ = ((((*this).re_) * (d)) + (((*this).im_) * (c)));
        (*this).re_ = re;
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
        let re = (re.as_ptr() as *const f64);
        let im = (im.as_ptr() as *const f64);
        (&raw mut (*this).re_).write((*re));
        (&raw mut (*this).im_).write((*im));
    }
    pub unsafe fn real_3(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const std_complex_double_);
        return (*this).re_;
    }
    pub unsafe fn imag_4(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const std_complex_double_);
        return (*this).im_;
    }
    pub unsafe fn real_5(this: LvalueRef<Self>, mut re: f64) {
        let this = (this.as_ptr() as *mut std_complex_double_);
        (*this).re_ = re;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<f64>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = (this.as_ptr() as *mut std_complex_double_);
        let value = (value.as_ptr() as *const f64);
        (*this).re_ += (*value);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_13_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = (this.as_ptr() as *mut std_complex_double_);
        let other = (other.as_ptr() as *const std_complex_double_);
        (*this).re_ += std_complex_double_::real_3(LvalueRef::bind(&raw const (*other)));
        (*this).im_ += std_complex_double_::imag_4(LvalueRef::bind(&raw const (*other)));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign_14_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = (this.as_ptr() as *mut std_complex_double_);
        let other = (other.as_ptr() as *const std_complex_double_);
        (*this).re_ -= std_complex_double_::real_3(LvalueRef::bind(&raw const (*other)));
        (*this).im_ -= std_complex_double_::imag_4(LvalueRef::bind(&raw const (*other)));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_mul_assign_15_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = (this.as_ptr() as *mut std_complex_double_);
        let other = (other.as_ptr() as *const std_complex_double_);
        let c: f64 = std_complex_double_::real_3(LvalueRef::bind(&raw const (*other)));
        let d: f64 = std_complex_double_::imag_4(LvalueRef::bind(&raw const (*other)));
        let re: f64 = ((((*this).re_) * (c)) - (((*this).im_) * (d)));
        (*this).im_ = ((((*this).re_) * (d)) + (((*this).im_) * (c)));
        (*this).re_ = re;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_div_assign_16_double(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_complex_double_>>,
    ) -> LvalueRef<std_complex_double_> {
        let this = (this.as_ptr() as *mut std_complex_double_);
        let other = (other.as_ptr() as *const std_complex_double_);
        let mut c: f64 = std_complex_double_::real_3(LvalueRef::bind(&raw const (*other)));
        let mut d: f64 = std_complex_double_::imag_4(LvalueRef::bind(&raw const (*other)));
        let mut scale: i32 = 0;
        let exponent: f64 = libcc2rs::math::logb((((c).abs()).max(((d).abs()))));
        if (exponent).is_finite() {
            scale = (exponent as i32);
            c = libcc2rs::math::scalbn((c), (-scale));
            d = libcc2rs::math::scalbn((d), (-scale));
        }
        let norm: f64 = (((c) * (c)) + ((d) * (d)));
        let re: f64 = libcc2rs::math::scalbn(
            (((((*this).re_) * (c)) + (((*this).im_) * (d))) / (norm)),
            (-scale),
        );
        (*this).im_ = libcc2rs::math::scalbn(
            (((((*this).im_) * (c)) - (((*this).re_) * (d))) / (norm)),
            (-scale),
        );
        (*this).re_ = re;
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_add_0(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<f64>>,
) -> std_complex_double_ {
    let a = (a.as_ptr() as *const std_complex_double_);
    let b = (b.as_ptr() as *const f64);
    let mut result: std_complex_double_ = (*a);
    std_complex_double_::operator_add_assign(LvalueRef::bind(&raw mut result), LvalueRef::bind(b));
    return result;
}
pub unsafe fn operator_add_1(
    a: LvalueRef<Const<f64>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let a = (a.as_ptr() as *const f64);
    let b = (b.as_ptr() as *const std_complex_double_);
    object!(result, (std_complex_double_), |result| {
        temporary!(__tmp_0: f64 = ZeroInitialization::zero_init());
        std_complex_double_::constructor_1(
            result,
            LvalueRef::bind(a),
            LvalueRef::bind(temporary!(__tmp_0 = 0_f64)),
        )
    });
    std_complex_double_::operator_add_assign_13_double(
        LvalueRef::bind(&raw mut result),
        LvalueRef::bind(b),
    );
    return result;
}
pub unsafe fn operator_mul_2(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> std_complex_double_ {
    let a = (a.as_ptr() as *const std_complex_double_);
    let b = (b.as_ptr() as *const std_complex_double_);
    let mut result: std_complex_double_ = (*a);
    std_complex_double_::operator_mul_assign_15_double(
        LvalueRef::bind(&raw mut result),
        LvalueRef::bind(b),
    );
    return result;
}
pub unsafe fn operator_eq_3(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_complex_double_);
    let b = (b.as_ptr() as *const std_complex_double_);
    return ((std_complex_double_::real_3(LvalueRef::bind(&raw const (*a))))
        == (std_complex_double_::real_3(LvalueRef::bind(&raw const (*b)))))
        && ((std_complex_double_::imag_4(LvalueRef::bind(&raw const (*a))))
            == (std_complex_double_::imag_4(LvalueRef::bind(&raw const (*b)))));
}
pub unsafe fn operator_eq_4(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<f64>>,
) -> bool {
    let a = (a.as_ptr() as *const std_complex_double_);
    let b = (b.as_ptr() as *const f64);
    return ((std_complex_double_::real_3(LvalueRef::bind(&raw const (*a)))) == (*b))
        && ((std_complex_double_::imag_4(LvalueRef::bind(&raw const (*a)))) == (0_f64));
}
pub unsafe fn operator_ne_5(
    a: LvalueRef<Const<std_complex_double_>>,
    b: LvalueRef<Const<std_complex_double_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_complex_double_);
    let b = (b.as_ptr() as *const std_complex_double_);
    return !({
        let _a: *const std_complex_double_ = a;
        operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(b))
    });
}
pub unsafe fn operator_shl_6(
    os: LvalueRef<Stream>,
    value: LvalueRef<Const<std_complex_double_>>,
) -> LvalueRef<Stream> {
    let os = (os.as_ptr() as *mut Stream);
    let value = (value.as_ptr() as *const std_complex_double_);
    let mut str: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
    let _dtor_str = DestroyGuard::new(&raw mut str);
    (str).set_flags(((*os).flags()), !0);
    (str).set_precision(((*os).precision()));
    {
        match (({
            match (({
                (str).put(('(' as libc::c_char));
                &raw mut (str)
            } as *mut Stream),)
            {
                (__tmp_2,) => {
                    (*__tmp_2)
                        .put((std_complex_double_::real_3(LvalueRef::bind(&raw const (*value)))));
                }
            };
            {
                (str).put((',' as libc::c_char));
                &raw mut (str)
            }
        } as *mut Stream),)
        {
            (__tmp_1,) => {
                (*__tmp_1).put((std_complex_double_::imag_4(LvalueRef::bind(&raw const (*value)))));
            }
        };
        {
            (str).put((')' as libc::c_char));
        }
    };
    return LvalueRef::bind({
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*os).put_str(&string_bytes(
                (&(*temporary!(__tmp_3 = bytes_to_string((str).contents().to_vec())))),
            ));
            &mut (*os)
        })
    });
}
pub unsafe fn abs_7(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = (value.as_ptr() as *const std_complex_double_);
    return (std_complex_double_::real_3(LvalueRef::bind(&raw const (*value))))
        .hypot((std_complex_double_::imag_4(LvalueRef::bind(&raw const (*value)))));
}
pub unsafe fn arg_8(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = (value.as_ptr() as *const std_complex_double_);
    return (std_complex_double_::imag_4(LvalueRef::bind(&raw const (*value))))
        .atan2((std_complex_double_::real_3(LvalueRef::bind(&raw const (*value)))));
}
pub unsafe fn norm_9(value: LvalueRef<Const<std_complex_double_>>) -> f64 {
    let value = (value.as_ptr() as *const std_complex_double_);
    return (((std_complex_double_::real_3(LvalueRef::bind(&raw const (*value))))
        * (std_complex_double_::real_3(LvalueRef::bind(&raw const (*value)))))
        + ((std_complex_double_::imag_4(LvalueRef::bind(&raw const (*value))))
            * (std_complex_double_::imag_4(LvalueRef::bind(&raw const (*value))))));
}
pub unsafe fn conj_10(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = (value.as_ptr() as *const std_complex_double_);
    return {
        temporary!(__tmp_4: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: f64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
            std_complex_double_::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_4 = std_complex_double_::real_3(LvalueRef::bind(&raw const (*value)),)
                )),
                LvalueRef::bind(temporary!(
                    __tmp_5 = -std_complex_double_::imag_4(LvalueRef::bind(&raw const (*value)),)
                )),
            );
            __v
        }
    };
}
pub unsafe fn polar_11(
    rho: LvalueRef<Const<f64>>,
    theta: LvalueRef<Const<f64>>,
) -> std_complex_double_ {
    let rho = (rho.as_ptr() as *const f64);
    let theta = (theta.as_ptr() as *const f64);
    return {
        temporary!(__tmp_6: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: f64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
            std_complex_double_::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_6 = ((*rho) * ((*theta).cos())))),
                LvalueRef::bind(temporary!(__tmp_7 = ((*rho) * ((*theta).sin())))),
            );
            __v
        }
    };
}
pub unsafe fn exp_12(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = (value.as_ptr() as *const std_complex_double_);
    return {
        temporary!(__tmp_8: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_9: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_8 =
                    (std_complex_double_::real_3(LvalueRef::bind(&raw const (*value)),)).exp()
            );
            temporary!(
                __tmp_9 = std_complex_double_::imag_4(LvalueRef::bind(&raw const (*value)),)
            );
            polar_11(LvalueRef::bind(&mut __tmp_8), LvalueRef::bind(&mut __tmp_9))
        })
    };
}
pub unsafe fn log_13(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = (value.as_ptr() as *const std_complex_double_);
    return {
        temporary!(__tmp_10: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_11: f64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
            std_complex_double_::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_10 = (abs_7(LvalueRef::bind(value),)).ln())),
                LvalueRef::bind(temporary!(__tmp_11 = arg_8(LvalueRef::bind(value),))),
            );
            __v
        }
    };
}
pub unsafe fn sqrt_14(value: LvalueRef<Const<std_complex_double_>>) -> std_complex_double_ {
    let value = (value.as_ptr() as *const std_complex_double_);
    let x: f64 = std_complex_double_::real_3(LvalueRef::bind(&raw const (*value)));
    let y: f64 = std_complex_double_::imag_4(LvalueRef::bind(&raw const (*value)));
    if ((x) == (0_f64)) {
        let t: f64 = (((y).abs()) / (2_f64)).sqrt();
        return {
            temporary!(__tmp_12: f64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
                std_complex_double_::constructor_1(
                    &raw mut __v,
                    LvalueRef::bind(&t),
                    LvalueRef::bind(temporary!(__tmp_12 = if ((y) < (0_f64)) { -t } else { t })),
                );
                __v
            }
        };
    }
    let t: f64 = ((2_f64) * ((abs_7(LvalueRef::bind(value))) + ((x).abs()))).sqrt();
    let u: f64 = ((t) / (2_f64));
    if ((x) > (0_f64)) {
        return {
            temporary!(__tmp_13: f64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
                std_complex_double_::constructor_1(
                    &raw mut __v,
                    LvalueRef::bind(&u),
                    LvalueRef::bind(temporary!(__tmp_13 = ((y) / (t)))),
                );
                __v
            }
        };
    }
    return {
        temporary!(__tmp_14: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_15: f64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
            std_complex_double_::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_14 = (((y).abs()) / (t)))),
                LvalueRef::bind(temporary!(__tmp_15 = if ((y) < (0_f64)) { -u } else { u })),
            );
            __v
        }
    };
}
pub unsafe fn pow_15(
    x: LvalueRef<Const<std_complex_double_>>,
    y: LvalueRef<Const<i32>>,
) -> std_complex_double_ {
    let x = (x.as_ptr() as *const std_complex_double_);
    let y = (y.as_ptr() as *const i32);
    if {
        temporary!(__tmp_16: f64 = ZeroInitialization::zero_init());
        ({
            let _a: *const std_complex_double_ = x;
            temporary!(__tmp_16 = 0_f64);
            operator_eq_4(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_16))
        })
    } {
        return {
            temporary!(__tmp_17: f64 = ZeroInitialization::zero_init());
            temporary!(__tmp_18: f64 = ZeroInitialization::zero_init());
            temporary!(__tmp_19: f64 = ZeroInitialization::zero_init());
            temporary!(__tmp_20: f64 = ZeroInitialization::zero_init());
            if ((*y) == (0_i32)) {
                {
                    let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
                    std_complex_double_::constructor_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(__tmp_17 = 1_f64)),
                        LvalueRef::bind(temporary!(__tmp_18 = 0_f64)),
                    );
                    __v
                }
            } else {
                {
                    let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
                    std_complex_double_::constructor_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(__tmp_19 = 0_f64)),
                        LvalueRef::bind(temporary!(__tmp_20 = 0_f64)),
                    );
                    __v
                }
            }
        };
    }
    if ((std_complex_double_::imag_4(LvalueRef::bind(&raw const (*x)))) == (0_f64))
        && ((std_complex_double_::real_3(LvalueRef::bind(&raw const (*x)))) > (0_f64))
    {
        return {
            temporary!(__tmp_21: f64 = ZeroInitialization::zero_init());
            temporary!(__tmp_22: f64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
                std_complex_double_::constructor_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_21 = (std_complex_double_::real_3(LvalueRef::bind(&raw const (*x)),))
                            .powf(((*y) as f64))
                    )),
                    LvalueRef::bind(temporary!(__tmp_22 = 0_f64)),
                );
                __v
            }
        };
    }
    let t: std_complex_double_ = log_13(LvalueRef::bind(x));
    return {
        temporary!(__tmp_23: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_24: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_23 = (((*y) as f64)
                    * (std_complex_double_::real_3(LvalueRef::bind(&raw const t),)))
                .exp()
            );
            temporary!(
                __tmp_24 =
                    (((*y) as f64) * (std_complex_double_::imag_4(LvalueRef::bind(&raw const t),)))
            );
            polar_11(
                LvalueRef::bind(&mut __tmp_23),
                LvalueRef::bind(&mut __tmp_24),
            )
        })
    };
}
pub unsafe fn operator_literal_i_16(mut value: u64) -> std_complex_double_ {
    return {
        temporary!(__tmp_25: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_26: f64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_complex_double_ = ZeroInitialization::zero_init();
            std_complex_double_::constructor_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(__tmp_25 = 0_f64)),
                LvalueRef::bind(temporary!(__tmp_26 = (value as f64))),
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
    object!(a, (std_complex_double_), |a| {
        temporary!(__tmp_27: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_28: f64 = ZeroInitialization::zero_init());
        std_complex_double_::constructor_1(
            a,
            LvalueRef::bind(temporary!(__tmp_27 = 1_f64)),
            LvalueRef::bind(temporary!(__tmp_28 = 2_f64)),
        )
    });
    object!(b, (std_complex_double_), |b| {
        temporary!(__tmp_29: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_30: f64 = ZeroInitialization::zero_init());
        std_complex_double_::constructor_1(
            b,
            LvalueRef::bind(temporary!(__tmp_29 = 3_f64)),
            LvalueRef::bind(temporary!(__tmp_30 = (-1_i32 as f64))),
        )
    });
    let mut c: std_complex_double_ = {
        temporary!(__tmp_31: std_complex_double_ = ZeroInitialization::zero_init());
        temporary!(__tmp_32: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_31 = ({
                    let _a: *const std_complex_double_ = &a;
                    operator_mul_2(LvalueRef::bind(_a), LvalueRef::bind(&b))
                })
            );
            temporary!(__tmp_32 = 2_f64);
            operator_add_0(
                LvalueRef::bind(&mut __tmp_31),
                LvalueRef::bind(&mut __tmp_32),
            )
        })
    };
    libc::printf(
        c"%g %g\n".as_ptr() as *const libc::c_char,
        (std_complex_double_::real_3(LvalueRef::bind(&raw const c))),
        (std_complex_double_::imag_4(LvalueRef::bind(&raw const c))),
    );
    std_complex_double_::operator_div_assign_16_double(
        LvalueRef::bind(&raw mut c),
        LvalueRef::bind(&b),
    );
    std_complex_double_::operator_sub_assign_14_double(
        LvalueRef::bind(&raw mut c),
        LvalueRef::bind(&a),
    );
    libc::printf(
        c"%g %g\n".as_ptr() as *const libc::c_char,
        (std_complex_double_::real_3(LvalueRef::bind(&raw const c))),
        (std_complex_double_::imag_4(LvalueRef::bind(&raw const c))),
    );
    libc::printf(
        c"%g %g %g\n".as_ptr() as *const libc::c_char,
        (abs_7(LvalueRef::bind(&a))),
        (arg_8(LvalueRef::bind(&a))),
        (norm_9(LvalueRef::bind(&a))),
    );
    let mut e: std_complex_double_ = {
        temporary!(__tmp_34: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_35: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_33: std_complex_double_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_33,
                std_complex_double_::constructor_1(
                    &raw mut __tmp_33,
                    LvalueRef::bind(temporary!(__tmp_34 = 0_f64)),
                    LvalueRef::bind(temporary!(__tmp_35 = 1_f64))
                )
            );
            exp_12(LvalueRef::bind(&mut __tmp_33))
        })
    };
    libc::printf(
        c"%.4f %.4f\n".as_ptr() as *const libc::c_char,
        (std_complex_double_::real_3(LvalueRef::bind(&raw const e))),
        (std_complex_double_::imag_4(LvalueRef::bind(&raw const e))),
    );
    let mut p: std_complex_double_ = {
        temporary!(__tmp_36: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_37: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_36 = 2_f64);
            temporary!(__tmp_37 = 0.5_f64);
            polar_11(
                LvalueRef::bind(&mut __tmp_36),
                LvalueRef::bind(&mut __tmp_37),
            )
        })
    };
    libc::printf(
        c"%.4f %.4f\n".as_ptr() as *const libc::c_char,
        (std_complex_double_::real_3(LvalueRef::bind(&raw const p))),
        (std_complex_double_::imag_4(LvalueRef::bind(&raw const p))),
    );
    {
        temporary!(__tmp_40: std_complex_double_ = ZeroInitialization::zero_init());
        match (((({
            let _os: *mut Stream = &mut (*match (((({
                let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                operator_shl_6(LvalueRef::bind(_os), LvalueRef::bind(&a))
            })
            .as_ptr() as *mut Stream)
                as *mut Stream),)
            {
                (__tmp_39,) => {
                    (*__tmp_39).put((' ' as libc::c_char));
                    &mut (*__tmp_39)
                }
            });
            temporary!(__tmp_40 = conj_10(LvalueRef::bind(&b),));
            operator_shl_6(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_40))
        })
        .as_ptr() as *mut Stream) as *mut Stream),)
        {
            (__tmp_38,) => {
                (*__tmp_38).put(('\n' as libc::c_char));
            }
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (({
            let _a: *const std_complex_double_ = &a;
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) as i32),
        (({
            let _a: *const std_complex_double_ = &a;
            operator_ne_5(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) as i32),
    );
    object!(f, (std_complex_float_), |f| {
        temporary!(__tmp_41: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_42: f32 = ZeroInitialization::zero_init());
        std_complex_float_::constructor_1(
            f,
            LvalueRef::bind(temporary!(__tmp_41 = 2_f32)),
            LvalueRef::bind(temporary!(__tmp_42 = 0_f32)),
        )
    });
    {
        temporary!(__tmp_44: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_45: f32 = ZeroInitialization::zero_init());
        temporary!(__tmp_43: std_complex_float_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_43,
                std_complex_float_::constructor_1(
                    &raw mut __tmp_43,
                    LvalueRef::bind(temporary!(__tmp_44 = 0_f32)),
                    LvalueRef::bind(temporary!(__tmp_45 = 1_f32))
                )
            );
            std_complex_float_::operator_mul_assign_15_float(
                LvalueRef::bind(&raw mut f),
                LvalueRef::bind(&mut __tmp_43),
            )
        })
    };
    libc::printf(
        c"%g %g\n".as_ptr() as *const libc::c_char,
        (std_complex_float_::real_3(LvalueRef::bind(&raw const f)) as f64),
        (-std_complex_float_::imag_4(LvalueRef::bind(&raw const f)) as f64),
    );
    let mut l: std_complex_double_ = {
        temporary!(__tmp_46: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_47: std_complex_double_ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_46 = 3_f64);
            temporary!(__tmp_47 = operator_literal_i_16(4_u64,));
            operator_add_1(
                LvalueRef::bind(&mut __tmp_46),
                LvalueRef::bind(&mut __tmp_47),
            )
        })
    };
    {
        temporary!(__tmp_48: std_complex_double_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%g %g\n".as_ptr() as *const libc::c_char,
            (abs_7(LvalueRef::bind(&l))),
            (std_complex_double_::real_3(LvalueRef::bind(
                &(*(temporary!(__tmp_48 = sqrt_14(LvalueRef::bind(&l),)))),
            ))),
        )
    };
    std_complex_double_::real_5(LvalueRef::bind(&raw mut a), 9_f64);
    {
        temporary!(__tmp_50: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_49: std_complex_double_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%g\n".as_ptr() as *const libc::c_char,
            (std_complex_double_::real_3(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_49 = ({
                        temporary!(__tmp_50 = 2);
                        pow_15(LvalueRef::bind(&a), LvalueRef::bind(&mut __tmp_50))
                    })
                ))),
            ))),
        )
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
