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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct pole {
    pub at: ::libcc2rs::Complex<f64>,
    pub gain: ::libcc2rs::Complex<f32>,
    pub order: i32,
}
pub static mut unit_0: std::cell::LazyCell<::libcc2rs::Complex<f64>> = std::cell::LazyCell::new(
    || unsafe {
        ( ( 0.5_f64 ) + ( <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(( ( 2_f32 ) * ( ( ::libcc2rs::Complex::new(0 as f32, 1_f32 ) ) ) ) ) ) )
    },
);
pub static mut table_1: std::cell::LazyCell<[::libcc2rs::Complex<f64>; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(1_f64),
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
                (::libcc2rs::Complex::new(0 as f32, 1_f32)),
            ),
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
                ((2_f32) - (::libcc2rs::Complex::new(0 as f32, 1_f32))),
            ),
        ]
    });
pub unsafe fn show_2(mut z: ::libcc2rs::Complex<f64>) {
    libc::printf(
        (c"(%g,%g) ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((z).re),
        ((z).im),
    );
}
pub unsafe fn showf_3(mut z: ::libcc2rs::Complex<f32>) {
    libc::printf(
        (c"(%g,%g) ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((z).re) as f64),
        (((z).im) as f64),
    );
}
pub unsafe fn fft_4(mut a: *mut ::libcc2rs::Complex<f64>, mut n: i32, mut inverse: i32) {
    {
        let mut i: i32 = 1;
        let mut j: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                let mut bit: i32 = ((n) >> (1));
                'loop_: while (((j) & (bit)) != 0) {
                    'for_body: {
                        j ^= bit;
                    }
                    bit >>= 1;
                }
                j ^= bit;
                if ((i) < (j)) {
                    let mut t: ::libcc2rs::Complex<f64> = (*a.offset((i) as isize));
                    (*a.offset((i) as isize)) = (*a.offset((j) as isize));
                    (*a.offset((j) as isize)) = (t).clone();
                }
            }
            i.prefix_inc();
        }
    }
    {
        let mut len: i32 = 2;
        'loop_: while ((len) <= (n)) {
            'for_body: {
                let mut wlen: ::libcc2rs::Complex<f64> = libcc2rs::c_cexp(
                    ((<::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<
                        ::libcc2rs::Complex<f32>,
                    >>::cast_from(
                        (::libcc2rs::Complex::new(0 as f32, 1_f32))
                    )) * ((((2_f64) * (3.141592653589793_f64)) / (len as f64))
                        * ((if (inverse != 0) { -1_i32 } else { 1 }) as f64))),
                );
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (n)) {
                        'for_body: {
                            let mut w: ::libcc2rs::Complex<f64> =
                                <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                                    1_f64,
                                );
                            {
                                let mut k: i32 = 0;
                                'loop_: while ((k) < ((len) / (2))) {
                                    'for_body: {
                                        let mut u: ::libcc2rs::Complex<f64> =
                                            (*a.offset(((i) + (k)) as isize));
                                        let mut v: ::libcc2rs::Complex<f64> = ((*a
                                            .offset((((i) + (k)) + ((len) / (2))) as isize))
                                            * (w));
                                        (*a.offset(((i) + (k)) as isize)) = ((u) + (v));
                                        (*a.offset((((i) + (k)) + ((len) / (2))) as isize)) =
                                            ((u) - (v));
                                        w *= (wlen).clone();
                                    }
                                    k.prefix_inc();
                                }
                            }
                        }
                        i += len;
                    }
                }
            }
            len <<= 1;
        }
    }
    if (inverse != 0) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*a.offset((i) as isize)) /= (n as f64);
                }
                i.prefix_inc();
            }
        }
    }
}
pub unsafe fn apply_5(
    mut f: Option<unsafe fn(::libcc2rs::Complex<f64>) -> ::libcc2rs::Complex<f64>>,
    mut z: ::libcc2rs::Complex<f64>,
) -> ::libcc2rs::Complex<f64> {
    return (f).unwrap()(z);
}
pub unsafe fn square_6(mut z: ::libcc2rs::Complex<f64>) -> ::libcc2rs::Complex<f64> {
    return ((z) * (z));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    show_2((*std::cell::LazyCell::force_mut(&mut *&raw mut unit_0)));
    show_2((*std::cell::LazyCell::force_mut(&mut *&raw mut table_1))[(1) as usize]);
    show_2(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut table_1))[(1) as usize])
            * ((*std::cell::LazyCell::force_mut(&mut *&raw mut table_1))[(2) as usize])),
    );
    show_2(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut unit_0))
            / ((*std::cell::LazyCell::force_mut(&mut *&raw mut table_1))[(2) as usize])),
    );
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
    let mut heap: *mut ::libcc2rs::Complex<f64> = (c_malloc(
        ((8_usize).wrapping_mul((::std::mem::size_of::<::libcc2rs::Complex<f64>>() as usize))),
    ) as *mut ::libcc2rs::Complex<f64>);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*heap.offset((i) as isize)) = <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<
                    f64,
                >>::cast_from((((i) % (3)) as f64));
            }
            i.prefix_inc();
        }
    }
    fft_4(heap, 8, 0);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                libc::printf(
                    (c"%.6f %.6f\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    ((*heap.offset((i) as isize)).re),
                    ((*heap.offset((i) as isize)).im),
                );
            }
            i.prefix_inc();
        }
    }
    fft_4(heap, 8, 1);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                libc::printf(
                    (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    ((((*heap.offset((i) as isize)).re).round() as i64) as i32),
                );
            }
            i.prefix_inc();
        }
    }
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
    let mut parts: *mut f64 = (heap as *mut f64);
    (*parts.offset((1) as isize)) = 42_f64;
    show_2((*heap.offset((0) as isize)));
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
    c_free((heap as *mut ::libc::c_void));
    let mut p: pole = pole {
        at: <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
            ((1_f32) + (::libcc2rs::Complex::new(0 as f32, 1_f32))),
        ),
        gain: <::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<f32>>::cast_from(2.5_f32),
        order: 3,
    };
    p.at += 2_f64;
    p.at *= <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
        (p.gain).clone(),
    );
    p.gain -= (::libcc2rs::Complex::new(0 as f32, 1_f32));
    p.gain =
        <::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f64>>>::cast_from(
            (<::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
                p.gain,
            ) / 2_f64),
        );
    show_2(p.at);
    showf_3(p.gain);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (p.order),
    );
    let mut z: ::libcc2rs::Complex<f64> =
        <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
            ((3_f32) - ((4_f32) * (::libcc2rs::Complex::new(0 as f32, 1_f32)))),
        );
    let mut im: *mut f64 = (&mut (z).im as *mut f64);
    (*im) += 1_f64;
    (z).re *= 2_f64;
    show_2(z);
    show_2(-z);
    show_2(!z);
    show_2(libcc2rs::c_conj((z)));
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
    libc:: printf ( ( c"%d %d %d %d\n" .as_ptr() .cast_mut() ) .cast_const() as *const libc::c_char , ( ( ( ( ( z ) == ( <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(( ( 6_f32 ) - ( ( ( 3_f32 ) * ( ( ::libcc2rs::Complex::new(0 as f32, 1_f32 ) ) ) ) ) ) ) ) ) ) as i32 ) ) , ( ( ( ( ( z ) != ( 6_f64 ) ) ) as i32 ) ) , ( ( ! ( <bool as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) ) as i32 ) ) , ( if <bool as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) { 1 } else { 0 } ) , ) ;
    let mut r: f64 =
        <f64 as ::libcc2rs::CastFrom<::libcc2rs::Complex<f64>>>::cast_from((z).clone());
    let mut n: i32 =
        (<f64 as ::libcc2rs::CastFrom<::libcc2rs::Complex<f64>>>::cast_from((z).clone()) as i32);
    let mut b: bool = <bool as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
        ((0_f32) * (::libcc2rs::Complex::new(0 as f32, 1_f32))),
    );
    let mut narrow: ::libcc2rs::Complex<f32> = <::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<
        ::libcc2rs::Complex<f64>,
    >>::cast_from((z).clone());
    libc::printf(
        (c"%g %d %d %zu %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (n),
        (b as i32),
        (::std::mem::size_of::<::libcc2rs::Complex<f32>>()),
        (::std::mem::align_of::<::libcc2rs::Complex<f64>>()),
    );
    showf_3(((narrow) * (2_f32)));
    show_2(((5_f64) / (z)));
    show_2(((2_f64) - (z)));
    show_2(((z) + (1.5_f32 as f64)));
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
    show_2(libcc2rs::c_csqrt(
        (<::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from((-1_i32 as f64))),
    ));
    show_2(libcc2rs::c_cpow(
        (<::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
            (::libcc2rs::Complex::new(0 as f32, 1_f32)),
        )),
        (<::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(2_f64)),
    ));
    show_2(libcc2rs::c_clog((z)));
    show_2(libcc2rs::c_cproj(
        (<::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
            ((f32::INFINITY) + ((0_f32) * (::libcc2rs::Complex::new(0 as f32, 1_f32)))),
        )),
    ));
    showf_3(libcc2rs::c_csinf(
        (<::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<f32>>::cast_from(1_f32)),
    ));
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
    libc:: printf ( ( c"%.10g %.10g %.10g\n" .as_ptr() .cast_mut() ) .cast_const() as *const libc::c_char , ( libcc2rs::c_cabs((<::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(( ( 3_f32 ) + ( ( ( 4_f32 ) * ( ( ::libcc2rs::Complex::new(0 as f32, 1_f32 ) ) ) ) ) ) ) )) ) , ( libcc2rs::c_carg((<::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<f64>>::cast_from(( - 1_i32 as f64 ) ) )) ) , ( ( ( libcc2rs::c_cabsf((narrow )) ) as f64 ) ) , ) ;
    show_2(apply_5(
        Some(square_6 as unsafe fn(::libcc2rs::Complex<f64>) -> ::libcc2rs::Complex<f64>),
        <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
            ((1_f32) + (::libcc2rs::Complex::new(0 as f32, 1_f32))),
        ),
    ));
    show_2(apply_5(
        Some(csqrt_pointer_7 as unsafe fn(::libcc2rs::Complex<f64>) -> ::libcc2rs::Complex<f64>),
        <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
            ((2_f32) * (::libcc2rs::Complex::new(0 as f32, 1_f32))),
        ),
    ));
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
    show_2(::libcc2rs::Complex::new(0_f64, -0_f64));
    show_2(<::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<
        ::libcc2rs::Complex<f32>,
    >>::cast_from(
        (((f32::INFINITY) * (::libcc2rs::Complex::new(0 as f32, 1_f32)))
            * ((1_f32) + (::libcc2rs::Complex::new(0 as f32, 1_f32)))),
    ));
    show_2(
        ((<::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
            ((1_f32) + (::libcc2rs::Complex::new(0 as f32, 1_f32))),
        )) / (0_f64)),
    );
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
    let mut l: ::libcc2rs::Complex<f64> =
        ((1.5_f64) + (::libcc2rs::Complex::new(0 as f64, 2.5_f64)));
    libcc2rs::unsafe_va::vprintf(
        (c"%Lg %Lg\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        [((l).re).into(), ((l).im).into()].as_ptr(),
    );
    let mut c: ::libcc2rs::Complex<f64> = ::libcc2rs::Complex::new(1_f64, 2_f64);
    let mut d: ::libcc2rs::Complex<f64> =
        <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(7_f64);
    show_2(c);
    show_2(d);
    show_2(::libcc2rs::Complex::new(3_f64, 4_f64));
    show_2(c.postfix_inc());
    show_2((*c.prefix_dec()));
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
    return 0;
}
pub unsafe fn csqrt_pointer_7(mut arg0: ::libcc2rs::Complex<f64>) -> ::libcc2rs::Complex<f64> {
    return libcc2rs::c_csqrt((arg0));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const unit_0);
    std::cell::LazyCell::force(&*&raw const table_1);
}
