extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn all_0(mut x: f64, mut y: f64) {
    let e: Value<i32> = Rc::new(RefCell::new(0_i32));
    let ip: Value<f64> = Rc::new(RefCell::new(0_f64));
    let q: Value<i32> = Rc::new(RefCell::new(0_i32));
    printf!(
        b"%g %g %g %g %g %g\n",
        (x).sqrt(),
        (x).sin(),
        (x).cos(),
        (x).tan(),
        (x).exp(),
        (x).ln()
    );
    printf!(
        b"%g %g %g %g %g %g\n",
        libcc2rs::math::asinh((x)),
        libcc2rs::math::acosh((x)),
        libcc2rs::math::atanh((y)),
        libcc2rs::math::erf((x)),
        libcc2rs::math::tgamma((x)),
        libcc2rs::math::lgamma((x))
    );
    printf!(
        b"%g %g %g %g %g\n",
        (x).powf((y)),
        (x) % (y),
        libcc2rs::math::remainder((x), (y)),
        (x).hypot((y)),
        (x).mul_add((y), (x))
    );
    printf!(
        b"%g %d ",
        {
            let (__result, __out) = libcc2rs::math::frexp((x));
            (e.as_pointer()).write(__out);
            __result
        },
        (*e.borrow())
    );
    printf!(
        b"%g %g ",
        {
            let __x = (x);
            let __out = __x.trunc();
            (ip.as_pointer()).write(__out);
            if __x.is_infinite() {
                0.0_f64.copysign(__x)
            } else {
                (__x - __out).copysign(__x)
            }
        },
        ((*ip.borrow()) as f64)
    );
    printf!(
        b"%g %d\n",
        {
            let (__result, __out) = libcc2rs::math::remquo((x), (y));
            (q.as_pointer()).write(__out);
            __result
        },
        ((*q.borrow()) & 7)
    );
    printf!(
        b"%g %g %g %d %g\n",
        libcc2rs::math::scalbn((x), (3)),
        libcc2rs::math::scalbn((x), (-1_i32)),
        libcc2rs::math::logb((x)),
        libcc2rs::math::ilogb((x)),
        libcc2rs::math::nextafter((x), (y))
    );
    printf!(
        b"%ld %lld %ld %g %g %g\n",
        (x).round() as i64,
        (y).round() as i64,
        (x).round_ties_even() as i64,
        (x).round_ties_even(),
        (y).round_ties_even(),
        libcc2rs::math::fdim((x), (y))
    );
    printf!(
        b"%d %d %d %d %d %d\n",
        (((x).is_nan()) as i32),
        (((x).is_infinite()) as i32),
        (((x).is_normal()) as i32),
        (((y).is_sign_negative()) as i32),
        ((libcc2rs::math::fpclassify((x).classify()) == 4) as i32),
        (((x) > (y)) as i32)
    );
}
pub fn all_1(mut x: f32, mut y: f32) {
    let e: Value<i32> = Rc::new(RefCell::new(0_i32));
    let ip: Value<f32> = Rc::new(RefCell::new(0_f32));
    let q: Value<i32> = Rc::new(RefCell::new(0_i32));
    printf!(
        b"%g %g %g %g %g %g\n",
        (((x).sqrt()) as f64),
        (((x).sin()) as f64),
        (((x).cos()) as f64),
        (((x).tan()) as f64),
        (((x).exp()) as f64),
        (((x).ln()) as f64)
    );
    printf!(
        b"%g %g %g %g %g %g\n",
        ((libcc2rs::math::asinhf((x))) as f64),
        ((libcc2rs::math::acoshf((x))) as f64),
        ((libcc2rs::math::atanhf((y))) as f64),
        ((libcc2rs::math::erff((x))) as f64),
        ((libcc2rs::math::tgammaf((x))) as f64),
        ((libcc2rs::math::lgammaf((x))) as f64)
    );
    printf!(
        b"%g %g %g %g %g\n",
        (((x).powf((y))) as f64),
        (((x) % (y)) as f64),
        ((libcc2rs::math::remainderf((x), (y))) as f64),
        (((x).hypot((y))) as f64),
        (((x).mul_add((y), (x))) as f64)
    );
    printf!(
        b"%g %d ",
        (({
            let (__result, __out) = libcc2rs::math::frexpf((x));
            (e.as_pointer()).write(__out);
            __result
        }) as f64),
        (*e.borrow())
    );
    printf!(
        b"%g %g ",
        (({
            let __x = (x);
            let __out = __x.trunc();
            (ip.as_pointer()).write(__out);
            if __x.is_infinite() {
                0.0_f32.copysign(__x)
            } else {
                (__x - __out).copysign(__x)
            }
        }) as f64),
        ((*ip.borrow()) as f64)
    );
    printf!(
        b"%g %d\n",
        (({
            let (__result, __out) = libcc2rs::math::remquof((x), (y));
            (q.as_pointer()).write(__out);
            __result
        }) as f64),
        ((*q.borrow()) & 7)
    );
    printf!(
        b"%g %g %g %d %g\n",
        ((libcc2rs::math::scalbnf((x), (3))) as f64),
        ((libcc2rs::math::scalbnf((x), (-1_i32))) as f64),
        ((libcc2rs::math::logbf((x))) as f64),
        libcc2rs::math::ilogbf((x)),
        ((libcc2rs::math::nextafterf((x), (y))) as f64)
    );
    printf!(
        b"%ld %lld %ld %g %g %g\n",
        (x).round() as i64,
        (y).round() as i64,
        (x).round_ties_even() as i64,
        (((x).round_ties_even()) as f64),
        (((y).round_ties_even()) as f64),
        ((libcc2rs::math::fdimf((x), (y))) as f64)
    );
    printf!(
        b"%d %d %d %d %d %d\n",
        (((x).is_nan()) as i32),
        (((x).is_infinite()) as i32),
        (((x).is_normal()) as i32),
        (((y).is_sign_negative()) as i32),
        ((libcc2rs::math::fpclassify((x).classify()) == 4) as i32),
        (((x) > (y)) as i32)
    );
}
pub fn all_2(mut x: f64, mut y: f64) {
    let e: Value<i32> = Rc::new(RefCell::new(0_i32));
    let ip: Value<f64> = Rc::new(RefCell::new(0_f64));
    let q: Value<i32> = Rc::new(RefCell::new(0_i32));
    printf!(
        b"%g %g %g %g %g %g\n",
        (x).sqrt(),
        (x).sin(),
        (x).cos(),
        (x).tan(),
        (x).exp(),
        (x).ln()
    );
    printf!(
        b"%g %g %g %g %g %g\n",
        libcc2rs::math::asinh((x)),
        libcc2rs::math::acosh((x)),
        libcc2rs::math::atanh((y)),
        libcc2rs::math::erf((x)),
        libcc2rs::math::tgamma((x)),
        libcc2rs::math::lgamma((x))
    );
    printf!(
        b"%g %g %g %g %g\n",
        (x).powf((y)),
        (x) % (y),
        libcc2rs::math::remainder((x), (y)),
        (x).hypot((y)),
        (x).mul_add((y), (x))
    );
    printf!(
        b"%g %d ",
        {
            let (__result, __out) = libcc2rs::math::frexp((x));
            (e.as_pointer()).write(__out);
            __result
        },
        (*e.borrow())
    );
    printf!(
        b"%g %g ",
        {
            let __x = (x);
            let __out = __x.trunc();
            (ip.as_pointer()).write(__out);
            if __x.is_infinite() {
                0.0_f64.copysign(__x)
            } else {
                (__x - __out).copysign(__x)
            }
        },
        (*ip.borrow())
    );
    printf!(
        b"%g %d\n",
        {
            let (__result, __out) = libcc2rs::math::remquo((x), (y));
            (q.as_pointer()).write(__out);
            __result
        },
        ((*q.borrow()) & 7)
    );
    printf!(
        b"%g %g %g %d %g\n",
        libcc2rs::math::scalbn((x), (3)),
        libcc2rs::math::scalbn((x), (-1_i32)),
        libcc2rs::math::logb((x)),
        libcc2rs::math::ilogb((x)),
        libcc2rs::math::nextafter((x), (y))
    );
    printf!(
        b"%ld %lld %ld %g %g %g\n",
        (x).round() as i64,
        (y).round() as i64,
        (x).round_ties_even() as i64,
        (x).round_ties_even(),
        (y).round_ties_even(),
        libcc2rs::math::fdim((x), (y))
    );
    printf!(
        b"%d %d %d %d %d %d\n",
        (((x).is_nan()) as i32),
        (((x).is_infinite()) as i32),
        (((x).is_normal()) as i32),
        (((y).is_sign_negative()) as i32),
        ((libcc2rs::math::fpclassify((x).classify()) == 4) as i32),
        (((x) > (y)) as i32)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ all_0(2.5_f64, 0.75_f64) });
    ({ all_1(2.5_f32, 0.75_f32) });
    ({ all_2(2.5_f64, 0.75_f64) });
    ({ all_0(1000_f64, -3.5_f64) });
    let mut i: i32 = 4;
    printf!(
        b"%g %g %g %g %g\n",
        ((i) as f64).sqrt(),
        ({ sin_3(i,) }),
        ({ floor_4(i,) }),
        ({ exp_5(i,) }),
        ({ pow_6(i, 2,) })
    );
    printf!(
        b"%d %g %g\n",
        (((f32::NAN).is_nan()) as i32),
        (9_f64).sqrt(),
        (-2.5_f64).abs()
    );
    let d: Value<f64> = Rc::new(RefCell::new(0_f64));
    printf!(
        b"%g %g\n",
        {
            let __x = (-3.25_f64);
            let __out = __x.trunc();
            (d.as_pointer()).write(__out);
            if __x.is_infinite() {
                0.0_f64.copysign(__x)
            } else {
                (__x - __out).copysign(__x)
            }
        },
        (*d.borrow())
    );
    0
}
pub fn pow_6(mut x: i32, mut y: i32) -> f64 {
    return (x as f64).powf((y as f64));
}
pub fn sin_3(mut x: i32) -> f64 {
    return (x as f64).sin();
}
pub fn exp_5(mut x: i32) -> f64 {
    return (x as f64).exp();
}
pub fn floor_4(mut x: i32) -> f64 {
    return (x as f64).floor();
}
pub fn __cpp2rust_init_globals() {}
