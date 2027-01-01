extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct pole {
    #[offset(0)]
    #[byte_size(16)]
    pub at: ::libcc2rs::Complex<f64>,
    #[offset(16)]
    #[byte_size(8)]
    pub gain: ::libcc2rs::Complex<f32>,
    #[offset(24)]
    pub order: i32,
}
thread_local!(
    pub static unit_0: Value<::libcc2rs::Complex<f64>> =
        Rc::new(
            RefCell::new(
                0.5_f64
                    + <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<
                        ::libcc2rs::Complex<f32>,
                    >>::cast_from(
                        2_f32 * (::libcc2rs::Complex::new(0 as f32, 1_f32))
                    ),
            ),
        );
);
thread_local!(
    pub static table_1: Value<Box<[::libcc2rs::Complex<f64>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(1_f64),
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
                ::libcc2rs::Complex::new(0 as f32, 1_f32),
            ),
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
                2_f32 - (::libcc2rs::Complex::new(0 as f32, 1_f32)),
            ),
        ])));
);
pub fn show_2(mut z: ::libcc2rs::Complex<f64>) {
    printf!(b"(%g,%g) ", (z).re, (z).im);
}
pub fn showf_3(mut z: ::libcc2rs::Complex<f32>) {
    printf!(b"(%g,%g) ", ((z).re) as f64, ((z).im) as f64);
}
pub fn fft_4(mut a: Ptr<::libcc2rs::Complex<f64>>, mut n: i32, mut inverse: i32) {
    {
        let mut i: i32 = 1;
        let mut j: i32 = 0;
        'loop_: while i < n {
            'for_body: {
                let mut bit: i32 = n >> 1;
                'loop_: while (j & bit) != 0 {
                    'for_body: {
                        j ^= bit;
                    }
                    bit >>= 1;
                }
                j ^= bit;
                if i < j {
                    let mut t: ::libcc2rs::Complex<f64> = elem!(a, i).read();
                    elem!(a, i).write(elem!(a, j).read());
                    elem!(a, j).write((t).clone());
                }
            }
            i.prefix_inc();
        }
    }
    {
        let mut len: i32 = 2;
        'loop_: while len <= n {
            'for_body: {
                let mut wlen: ::libcc2rs::Complex<f64> =
                    libcc2rs::c_cexp(
                        <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<
                            ::libcc2rs::Complex<f32>,
                        >>::cast_from(::libcc2rs::Complex::new(
                            0 as f32, 1_f32,
                        )) * (((2_f64 * 3.141592653589793_f64) / (len as f64))
                            * ((if inverse != 0 { -1_i32 } else { 1 }) as f64)),
                    );
                {
                    let mut i: i32 = 0;
                    'loop_: while i < n {
                        'for_body: {
                            let mut w: ::libcc2rs::Complex<f64> =
                                <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                                    1_f64,
                                );
                            {
                                let mut k: i32 = 0;
                                'loop_: while k < (len / 2) {
                                    'for_body: {
                                        let mut u: ::libcc2rs::Complex<f64> =
                                            elem!(a, i + k).read();
                                        let mut v: ::libcc2rs::Complex<f64> = {
                                            elem!(a, (i + k) + (len / 2)).read()
                                        } * { (w).clone() };
                                        elem!(a, i + k).write(u + v);
                                        elem!(a, (i + k) + (len / 2)).write(u - v);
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
    if inverse != 0 {
        {
            let mut i: i32 = 0;
            'loop_: while i < n {
                'for_body: {
                    {
                        elem!(a, i).with_mut(|__v| *__v = *__v / (n as f64))
                    };
                }
                i.prefix_inc();
            }
        }
    }
}
pub fn apply_5(
    mut f: FnPtr<fn(::libcc2rs::Complex<f64>) -> ::libcc2rs::Complex<f64>>,
    mut z: ::libcc2rs::Complex<f64>,
) -> ::libcc2rs::Complex<f64> {
    return { f.call(z) };
}
pub fn square_6(mut z: ::libcc2rs::Complex<f64>) -> ::libcc2rs::Complex<f64> {
    return z * z;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        show_2({ (*unit_0.with(Value::clone).borrow()).clone() })
    };
    {
        show_2({ ((*table_1.with(Value::clone).borrow())[(1) as usize]).clone() })
    };
    {
        show_2({
            (*table_1.with(Value::clone).borrow())[(1) as usize]
                * (*table_1.with(Value::clone).borrow())[(2) as usize]
        })
    };
    {
        show_2({
            (*unit_0.with(Value::clone).borrow())
                / (*table_1.with(Value::clone).borrow())[(2) as usize]
        })
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let mut heap: Ptr<::libcc2rs::Complex<f64>> = libcc2rs::c_malloc(
        (8_usize).wrapping_mul(::std::mem::size_of::<::libcc2rs::Complex<f64>>() as usize),
    )
    .reinterpret_cast::<::libcc2rs::Complex<f64>>();
    {
        let mut i: i32 = 0;
        'loop_: while i < 8 {
            'for_body: {
                elem!(heap, i).write(
                    <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                        (i % 3) as f64,
                    ),
                );
            }
            i.prefix_inc();
        }
    }
    ({ fft_4((heap).clone(), 8, 0) });
    {
        let mut i: i32 = 0;
        'loop_: while i < 8 {
            'for_body: {
                printf!(
                    b"%.6f %.6f\n",
                    (elem!(heap, i).read()).re,
                    (elem!(heap, i).read()).im
                );
            }
            i.prefix_inc();
        }
    }
    ({ fft_4((heap).clone(), 8, 1) });
    {
        let mut i: i32 = 0;
        'loop_: while i < 8 {
            'for_body: {
                printf!(b"%d ", (((elem!(heap, i).read()).re).round() as i64) as i32);
            }
            i.prefix_inc();
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let mut parts: Ptr<f64> = heap.reinterpret_cast::<f64>();
    elem!(parts, 1).write(42_f64);
    {
        show_2(elem!(heap, 0).read())
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    libcc2rs::c_free((heap).to_any());
    let mut p: pole = pole {
        at: <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
            1_f32 + (::libcc2rs::Complex::new(0 as f32, 1_f32)),
        ),
        gain: <::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<f32>>::cast_from(2.5_f32),
        order: 3,
    };
    p.at += 2_f64;
    p.at *= <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
        p.gain.clone(),
    );
    p.gain -= ::libcc2rs::Complex::new(0 as f32, 1_f32);
    p.gain = {
        <::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f64>>>::cast_from(
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
                p.gain,
            ) / 2_f64,
        )
    };
    {
        show_2(p.at.clone())
    };
    {
        showf_3(p.gain.clone())
    };
    printf!(b"%d\n", p.order);
    let z: Value<::libcc2rs::Complex<f64>> = Rc::new(RefCell::new(
        <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
            3_f32 - (4_f32 * (::libcc2rs::Complex::new(0 as f32, 1_f32))),
        ),
    ));
    let mut im: Ptr<f64> = field_ptr!(z.as_pointer(), im);
    {
        im.with_mut(|__v| *__v = *__v + 1_f64)
    };
    (*z.borrow_mut()).re *= 2_f64;
    {
        show_2({ (*z.borrow()).clone() })
    };
    {
        show_2({ -(*z.borrow()) })
    };
    {
        show_2({ !(*z.borrow()) })
    };
    {
        show_2({ libcc2rs::c_conj(*z.borrow()) })
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    printf!( b"%d %d %d %d\n" ,   (   (*z.borrow()) == <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(  6_f32 - ( 3_f32 * ( ::libcc2rs::Complex::new(0 as f32, 1_f32 ) ) )   )   ) as i32   ,   (   (*z.borrow()) != 6_f64   ) as i32   ,   ! ( <bool as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from(( *z.borrow()  ).clone()) ) as i32   , if <bool as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from(( *z.borrow()  ).clone()) { 1 } else { 0 } );
    let mut r: f64 =
        <f64 as ::libcc2rs::CastFrom<::libcc2rs::Complex<f64>>>::cast_from((*z.borrow()).clone());
    let mut n: i32 =
        <f64 as ::libcc2rs::CastFrom<::libcc2rs::Complex<f64>>>::cast_from((*z.borrow()).clone())
            as i32;
    let mut b: bool = <bool as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
        0_f32 * (::libcc2rs::Complex::new(0 as f32, 1_f32)),
    );
    let mut narrow: ::libcc2rs::Complex<f32> = <::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<
        ::libcc2rs::Complex<f64>,
    >>::cast_from((*z.borrow()).clone());
    printf!(
        b"%g %d %d %zu %zu\n",
        r,
        n,
        b as i32,
        ::std::mem::size_of::<::libcc2rs::Complex<f32>>(),
        ::std::mem::align_of::<::libcc2rs::Complex<f64>>()
    );
    {
        showf_3(narrow * 2_f32)
    };
    {
        show_2({ 5_f64 / (*z.borrow()) })
    };
    {
        show_2({ 2_f64 - (*z.borrow()) })
    };
    {
        show_2({ (*z.borrow()) + (1.5_f32 as f64) })
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        show_2(libcc2rs::c_csqrt(
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(-1_i32 as f64),
        ))
    };
    {
        show_2(libcc2rs::c_cpow(
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
                ::libcc2rs::Complex::new(0 as f32, 1_f32),
            ),
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(2_f64),
        ))
    };
    {
        show_2({ libcc2rs::c_clog(*z.borrow()) })
    };
    {
        show_2(libcc2rs::c_cproj(
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
                (f32::INFINITY) + (0_f32 * (::libcc2rs::Complex::new(0 as f32, 1_f32))),
            ),
        ))
    };
    {
        showf_3(libcc2rs::c_csinf(
            <::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<f32>>::cast_from(1_f32),
        ))
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    printf!(
        b"%.10g %.10g %.10g\n",
        libcc2rs::c_cabs(<::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<
            ::libcc2rs::Complex<f32>,
        >>::cast_from(
            3_f32 + (4_f32 * (::libcc2rs::Complex::new(0 as f32, 1_f32)))
        )),
        libcc2rs::c_carg(
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(-1_i32 as f64)
        ),
        (libcc2rs::c_cabsf(narrow)) as f64
    );
    {
        show_2({
            apply_5 ( FnPtr::<fn(::libcc2rs::Complex< f64 > ,) -> ::libcc2rs::Complex< f64 > >::new(square_6) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(  1_f32 + ( ::libcc2rs::Complex::new(0 as f32, 1_f32 ) )   ) , )
        })
    };
    {
        show_2({
            apply_5 ( FnPtr::<fn(::libcc2rs::Complex< f64 > ,) -> ::libcc2rs::Complex< f64 > >::new(csqrt_pointer_7) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(  2_f32 * ( ::libcc2rs::Complex::new(0 as f32, 1_f32 ) )   ) , )
        })
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        show_2(::libcc2rs::Complex::new(0_f64, -0_f64))
    };
    {
        show_2(<::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<
            ::libcc2rs::Complex<f32>,
        >>::cast_from(
            ((f32::INFINITY) * (::libcc2rs::Complex::new(0 as f32, 1_f32)))
                * (1_f32 + (::libcc2rs::Complex::new(0 as f32, 1_f32))),
        ))
    };
    {
        show_2(
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
                1_f32 + (::libcc2rs::Complex::new(0 as f32, 1_f32)),
            ) / 0_f64,
        )
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let mut l: ::libcc2rs::Complex<f64> = 1.5_f64 + ::libcc2rs::Complex::new(0 as f64, 2.5_f64);
    printf!(b"%Lg %Lg\n", (l).re, (l).im);
    let mut c: ::libcc2rs::Complex<f64> = ::libcc2rs::Complex::new(1_f64, 2_f64);
    let mut d: ::libcc2rs::Complex<f64> =
        <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(7_f64);
    {
        show_2((c).clone())
    };
    {
        show_2((d).clone())
    };
    {
        show_2(::libcc2rs::Complex::new(3_f64, 4_f64))
    };
    {
        show_2(c.postfix_inc())
    };
    {
        show_2((*c.prefix_dec()).clone())
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    return 0;
}
pub fn csqrt_pointer_7(mut arg0: ::libcc2rs::Complex<f64>) -> ::libcc2rs::Complex<f64> {
    return libcc2rs::c_csqrt(arg0);
}
pub fn __cpp2rust_init_globals() {
    let _ = unit_0.with(|_| ());
    let _ = table_1.with(|_| ());
}
