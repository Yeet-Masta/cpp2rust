#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn show_0(mut name: *const libc::c_char, mut z: ::libcc2rs::Complex<f64>) {
    libc::printf(
        (c"%s %.6f %.6f\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (name),
        (((z).re) + (0_f64)),
        (((z).im) + (0_f64)),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut z: ::libcc2rs::Complex<f64> =
        ((0.5_f64)
            + ((0.25_f64)
                * (<::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<
                    ::libcc2rs::Complex<f32>,
                >>::cast_from((::libcc2rs::Complex::new(0 as f32, 1_f32))))));
    {
        {
            show_0(
                (c"cacos".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_cacos((z)),
            );
            show_0 ( ( c"cacosf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_cacosf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"cacosl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_cacos(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"casin".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_casin((z)),
            );
            show_0 ( ( c"casinf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_casinf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"casinl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_casin(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"catan".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_catan((z)),
            );
            show_0 ( ( c"catanf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_catanf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"catanl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_catan(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"ccos".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_ccos((z)),
            );
            show_0 ( ( c"ccosf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_ccosf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"ccosl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_ccos(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"csin".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_csin((z)),
            );
            show_0 ( ( c"csinf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_csinf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"csinl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_csin(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"ctan".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_ctan((z)),
            );
            show_0 ( ( c"ctanf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_ctanf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"ctanl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_ctan(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"cacosh".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_cacosh((z)),
            );
            show_0 ( ( c"cacoshf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_cacoshf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"cacoshl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_cacosh(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"casinh".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_casinh((z)),
            );
            show_0 ( ( c"casinhf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_casinhf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"casinhl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_casinh(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"catanh".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_catanh((z)),
            );
            show_0 ( ( c"catanhf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_catanhf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"catanhl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_catanh(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"ccosh".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_ccosh((z)),
            );
            show_0 ( ( c"ccoshf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_ccoshf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"ccoshl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_ccosh(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"csinh".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_csinh((z)),
            );
            show_0 ( ( c"csinhf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_csinhf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"csinhl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_csinh(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"ctanh".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_ctanh((z)),
            );
            show_0 ( ( c"ctanhf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_ctanhf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"ctanhl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_ctanh(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"cexp".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_cexp((z)),
            );
            show_0 ( ( c"cexpf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_cexpf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"cexpl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_cexp(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"clog".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_clog((z)),
            );
            show_0 ( ( c"clogf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_clogf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"clogl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_clog(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"csqrt".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_csqrt((z)),
            );
            show_0 ( ( c"csqrtf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_csqrtf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"csqrtl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_csqrt(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"conj".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_conj((z)),
            );
            show_0 ( ( c"conjf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_conjf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"conjl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_conj(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"cproj".as_ptr().cast_mut()).cast_const(),
                libcc2rs::c_cproj((z)),
            );
            show_0 ( ( c"cprojf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_cprojf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
        };
        show_0(
            (c"cprojl".as_ptr().cast_mut()).cast_const(),
            libcc2rs::c_cproj(((z).clone())),
        )
    };
    {
        {
            show_0(
                (c"cabs".as_ptr().cast_mut()).cast_const(),
                <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                    libcc2rs::c_cabs((z)),
                ),
            );
            show_0(
                (c"cabsf".as_ptr().cast_mut()).cast_const(),
                <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                    ((libcc2rs::c_cabsf(
                        (<::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<
                            ::libcc2rs::Complex<f64>,
                        >>::cast_from((z).clone())),
                    )) as f64),
                ),
            )
        };
        show_0(
            (c"cabsl".as_ptr().cast_mut()).cast_const(),
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(libcc2rs::c_cabs(
                ((z).clone()),
            )),
        )
    };
    {
        {
            show_0(
                (c"carg".as_ptr().cast_mut()).cast_const(),
                <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                    libcc2rs::c_carg((z)),
                ),
            );
            show_0(
                (c"cargf".as_ptr().cast_mut()).cast_const(),
                <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                    ((libcc2rs::c_cargf(
                        (<::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<
                            ::libcc2rs::Complex<f64>,
                        >>::cast_from((z).clone())),
                    )) as f64),
                ),
            )
        };
        show_0(
            (c"cargl".as_ptr().cast_mut()).cast_const(),
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(libcc2rs::c_carg(
                ((z).clone()),
            )),
        )
    };
    {
        {
            show_0(
                (c"creal".as_ptr().cast_mut()).cast_const(),
                <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from((z).re),
            );
            show_0(
                (c"crealf".as_ptr().cast_mut()).cast_const(),
                <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                    (((<::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<
                        ::libcc2rs::Complex<f64>,
                    >>::cast_from((z).clone()))
                    .re) as f64),
                ),
            )
        };
        show_0(
            (c"creall".as_ptr().cast_mut()).cast_const(),
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(((z).clone()).re),
        )
    };
    {
        {
            show_0(
                (c"cimag".as_ptr().cast_mut()).cast_const(),
                <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from((z).im),
            );
            show_0(
                (c"cimagf".as_ptr().cast_mut()).cast_const(),
                <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                    (((<::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<
                        ::libcc2rs::Complex<f64>,
                    >>::cast_from((z).clone()))
                    .im) as f64),
                ),
            )
        };
        show_0(
            (c"cimagl".as_ptr().cast_mut()).cast_const(),
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(((z).clone()).im),
        )
    };
    show_0 ( ( c"cpow" .as_ptr() .cast_mut() ) .cast_const() , libcc2rs::c_cpow((z ), (<::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(( ( 2_f32 ) - ( ( ::libcc2rs::Complex::new(0 as f32, 1_f32 ) ) ) ) ) )) , ) ;
    show_0 ( ( c"cpowf" .as_ptr() .cast_mut() ) .cast_const() , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_cpowf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) ), (( ( 2_f32 ) - ( ( ::libcc2rs::Complex::new(0 as f32, 1_f32 ) ) ) ) )) ) , ) ;
    show_0 ( ( c"cpowl" .as_ptr() .cast_mut() ) .cast_const() , libcc2rs::c_cpow(((z ).clone() ), (<::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(( ( 2_f32 ) - ( ( ::libcc2rs::Complex::new(0 as f32, 1_f32 ) ) ) ) ) )) , ) ;
    let mut f: f32 = 2_f32;
    let mut zf: ::libcc2rs::Complex<f32> = <::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<
        ::libcc2rs::Complex<f64>,
    >>::cast_from((z).clone());
    show_0(
        (c"sqrt".as_ptr().cast_mut()).cast_const(),
        libcc2rs::c_csqrt((z)),
    );
    show_0(
        (c"sqrt".as_ptr().cast_mut()).cast_const(),
        <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
            libcc2rs::c_csqrtf((zf)),
        ),
    );
    libc::printf(
        (c"%.6f %zu %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((f).sqrt()) as f64),
        (::std::mem::size_of::<f32>()),
        (::std::mem::size_of::<f64>()),
    );
    show_0(
        (c"pow".as_ptr().cast_mut()).cast_const(),
        libcc2rs::c_cpow(
            (<::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from((f as f64))),
            (z),
        ),
    );
    libc::printf(
        (c"%.6f %.6f %.6f\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::c_cabs((z))),
        ((1_f64).exp()),
        ((f as f64).atan2((1_f64))),
    );
    let mut function: Option<unsafe fn(::libcc2rs::Complex<f64>) -> ::libcc2rs::Complex<f64>> =
        Some(csin_pointer_1 as unsafe fn(::libcc2rs::Complex<f64>) -> ::libcc2rs::Complex<f64>);
    show_0(
        (c"pointer".as_ptr().cast_mut()).cast_const(),
        (function).unwrap()(z),
    );
    return 0;
}
pub unsafe fn csin_pointer_1(mut arg0: ::libcc2rs::Complex<f64>) -> ::libcc2rs::Complex<f64> {
    return libcc2rs::c_csin((arg0));
}
pub unsafe fn __cpp2rust_init_globals() {}
