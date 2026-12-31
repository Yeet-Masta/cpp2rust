extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn show_0(mut name: Ptr<i8>, mut z: ::libcc2rs::Complex<f64>) {
    printf!(
        b"%s %.6f %.6f\n",
        (name).clone(),
        ((z).re + 0_f64),
        ((z).im + 0_f64)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut z : ::libcc2rs::Complex< f64 > = ( 0.5_f64 + ( 0.25_f64 * <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(( ::libcc2rs::Complex::new(0 as f32, 1_f32 ) ) ) ) ) ;
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"cacos"),
                    libcc2rs::c_cacos((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"cacosf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_cacosf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"cacosl"),
                libcc2rs::c_cacos(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"casin"),
                    libcc2rs::c_casin((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"casinf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_casinf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"casinl"),
                libcc2rs::c_casin(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"catan"),
                    libcc2rs::c_catan((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"catanf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_catanf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"catanl"),
                libcc2rs::c_catan(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"ccos"),
                    libcc2rs::c_ccos((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"ccosf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_ccosf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"ccosl"),
                libcc2rs::c_ccos(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"csin"),
                    libcc2rs::c_csin((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"csinf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_csinf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"csinl"),
                libcc2rs::c_csin(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"ctan"),
                    libcc2rs::c_ctan((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"ctanf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_ctanf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"ctanl"),
                libcc2rs::c_ctan(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"cacosh"),
                    libcc2rs::c_cacosh((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"cacoshf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_cacoshf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"cacoshl"),
                libcc2rs::c_cacosh(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"casinh"),
                    libcc2rs::c_casinh((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"casinhf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_casinhf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"casinhl"),
                libcc2rs::c_casinh(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"catanh"),
                    libcc2rs::c_catanh((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"catanhf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_catanhf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"catanhl"),
                libcc2rs::c_catanh(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"ccosh"),
                    libcc2rs::c_ccosh((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"ccoshf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_ccoshf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"ccoshl"),
                libcc2rs::c_ccosh(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"csinh"),
                    libcc2rs::c_csinh((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"csinhf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_csinhf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"csinhl"),
                libcc2rs::c_csinh(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"ctanh"),
                    libcc2rs::c_ctanh((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"ctanhf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_ctanhf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"ctanhl"),
                libcc2rs::c_ctanh(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"cexp"),
                    libcc2rs::c_cexp((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"cexpf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_cexpf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"cexpl"),
                libcc2rs::c_cexp(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"clog"),
                    libcc2rs::c_clog((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"clogf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_clogf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"clogl"),
                libcc2rs::c_clog(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"csqrt"),
                    libcc2rs::c_csqrt((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"csqrtf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_csqrtf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"csqrtl"),
                libcc2rs::c_csqrt(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"conj"),
                    libcc2rs::c_conj((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"conjf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_conjf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"conjl"),
                libcc2rs::c_conj(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"cproj"),
                    libcc2rs::c_cproj((z)),
                )
            });
            ({
                show_0 ( Ptr::<i8 >::from_string_literal(b"cprojf" ) , <::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(libcc2rs::c_cprojf((<::libcc2rs::Complex< f32 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f64 >>>::cast_from((z ).clone()) )) ) , )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"cprojl"),
                libcc2rs::c_cproj(((z).clone())),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"cabs"),
                    <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                        libcc2rs::c_cabs((z)),
                    ),
                )
            });
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"cabsf"),
                    <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                        ((libcc2rs::c_cabsf(
                            (<::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<
                                ::libcc2rs::Complex<f64>,
                            >>::cast_from((z).clone())),
                        )) as f64),
                    ),
                )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"cabsl"),
                <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                    libcc2rs::c_cabs(((z).clone())),
                ),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"carg"),
                    <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                        libcc2rs::c_carg((z)),
                    ),
                )
            });
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"cargf"),
                    <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                        ((libcc2rs::c_cargf(
                            (<::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<
                                ::libcc2rs::Complex<f64>,
                            >>::cast_from((z).clone())),
                        )) as f64),
                    ),
                )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"cargl"),
                <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                    libcc2rs::c_carg(((z).clone())),
                ),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"creal"),
                    <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from((z).re),
                )
            });
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"crealf"),
                    <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                        (((<::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<
                            ::libcc2rs::Complex<f64>,
                        >>::cast_from((z).clone()))
                        .re) as f64),
                    ),
                )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"creall"),
                <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                    ((z).clone()).re,
                ),
            )
        })
    };
    {
        {
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"cimag"),
                    <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from((z).im),
                )
            });
            ({
                show_0(
                    Ptr::<i8>::from_string_literal(b"cimagf"),
                    <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                        (((<::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<
                            ::libcc2rs::Complex<f64>,
                        >>::cast_from((z).clone()))
                        .im) as f64),
                    ),
                )
            })
        };
        ({
            show_0(
                Ptr::<i8>::from_string_literal(b"cimagl"),
                <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(
                    ((z).clone()).im,
                ),
            )
        })
    };
    ({
        show_0 ( Ptr::<i8 >::from_string_literal(b"cpow" ) , libcc2rs::c_cpow((z ), (<::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(( 2_f32 - ( ::libcc2rs::Complex::new(0 as f32, 1_f32 ) ) ) ) )) , )
    });
    ({
        show_0(
            Ptr::<i8>::from_string_literal(b"cpowf"),
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
                libcc2rs::c_cpowf(
                    (<::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<
                        ::libcc2rs::Complex<f64>,
                    >>::cast_from((z).clone())),
                    (2_f32 - (::libcc2rs::Complex::new(0 as f32, 1_f32))),
                ),
            ),
        )
    });
    ({
        show_0 ( Ptr::<i8 >::from_string_literal(b"cpowl" ) , libcc2rs::c_cpow(((z ).clone() ), (<::libcc2rs::Complex< f64 > as ::libcc2rs::CastFrom<::libcc2rs::Complex< f32 >>>::cast_from(( 2_f32 - ( ::libcc2rs::Complex::new(0 as f32, 1_f32 ) ) ) ) )) , )
    });
    let mut f: f32 = 2_f32;
    let mut zf: ::libcc2rs::Complex<f32> = <::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<
        ::libcc2rs::Complex<f64>,
    >>::cast_from((z).clone());
    ({
        show_0(
            Ptr::<i8>::from_string_literal(b"sqrt"),
            libcc2rs::c_csqrt((z)),
        )
    });
    ({
        show_0(
            Ptr::<i8>::from_string_literal(b"sqrt"),
            <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<::libcc2rs::Complex<f32>>>::cast_from(
                libcc2rs::c_csqrtf((zf)),
            ),
        )
    });
    printf!(
        b"%.6f %zu %zu\n",
        (((f).sqrt()) as f64),
        ::std::mem::size_of::<f32>(),
        ::std::mem::size_of::<f64>()
    );
    ({
        show_0(
            Ptr::<i8>::from_string_literal(b"pow"),
            libcc2rs::c_cpow(
                (<::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from((f as f64))),
                (z),
            ),
        )
    });
    printf!(
        b"%.6f %.6f %.6f\n",
        libcc2rs::c_cabs((z)),
        (1_f64).exp(),
        (f as f64).atan2((1_f64))
    );
    let mut function: FnPtr<fn(::libcc2rs::Complex<f64>) -> ::libcc2rs::Complex<f64>> =
        FnPtr::<fn(::libcc2rs::Complex<f64>) -> ::libcc2rs::Complex<f64>>::new(csin_pointer_1);
    ({
        show_0(
            Ptr::<i8>::from_string_literal(b"pointer"),
            ({ function.call((z).clone()) }),
        )
    });
    return 0;
}
pub fn csin_pointer_1(mut arg0: ::libcc2rs::Complex<f64>) -> ::libcc2rs::Complex<f64> {
    return libcc2rs::c_csin((arg0));
}
pub fn __cpp2rust_init_globals() {}
