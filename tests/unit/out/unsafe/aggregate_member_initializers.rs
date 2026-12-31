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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct P {
    pub w: i32,
    pub h: i32,
    pub area: i32,
    pub label: Vec<libc::c_char>,
    pub self_: *mut P,
    pub t: i32,
}
impl P {
    pub unsafe fn twice(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const P);
        return (((*this).area) * (2));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<P>) {
        let _a0 = (_a0.as_ptr() as *mut P);
        (&raw mut (*this).w).write((*_a0).w);
        (&raw mut (*this).h).write((*_a0).h);
        (&raw mut (*this).area).write((*_a0).area);
        (&raw mut (*this).label).write(std::mem::replace((&mut (*_a0).label), vec![0]));
        (&raw mut (*this).self_).write((*_a0).self_);
        (&raw mut (*this).t).write((*_a0).t);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).w).write(0_i32);
        (&raw mut (*this).h).write(0_i32);
        (&raw mut (*this).area).write((((*this).w) * ((*this).h)));
        (&raw mut (*this).label).write({
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __s =
                    ::std::slice::from_raw_parts((c"p".as_ptr()), libc::strlen((c"p".as_ptr())))
                        .to_vec();
                __s.extend_from_slice(
                    (&(*temporary!(
                        __tmp_0 = ((*this).area)
                            .format_into(&mut std::fmt::NumBuffer::new())
                            .bytes()
                            .map(|__b| __b as libc::c_char)
                            .chain([0])
                            .collect::<Vec<_>>()
                    ))),
                );
                __s
            }
        });
        (&raw mut (*this).self_).write(this);
        (&raw mut (*this).t).write(P::twice(LvalueRef::bind((this).cast_const())));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct In {
    pub a: i32,
    pub b: i32,
}
impl In {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).a).write(0_i32);
        (&raw mut (*this).b).write((((*this).a) + (1)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Out {
    pub x: i32,
    pub in_: In,
    pub in2: In,
    pub s: i32,
}
impl Out {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).x).write(0_i32);
        {
            (&raw mut (*&raw mut (*this).in_).a).write((*this).x);
            {
                let (__field, this) = (&raw mut (*&raw mut (*this).in_).b, &raw mut (*this).in_);
                (__field).write((((*this).a) + (1)));
            }
        };
        {
            (&raw mut (*&raw mut (*this).in2).a).write((*this).in_.b);
            {
                let (__field, this) = (&raw mut (*&raw mut (*this).in2).b, &raw mut (*this).in2);
                (__field).write((((*this).a) + (1)));
            }
        };
        (&raw mut (*this).s).write((((*this).in_.b) + ((*this).in2.b)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct L {
    pub k: i32,
    pub f: Option<unsafe fn(i32) -> i32>,
    pub r: i32,
}
impl L {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).k).write(0_i32);
        (&raw mut (*this).f).write(Some(|mut q: i32| -> i32 {
            unsafe {
                return q;
            }
        }));
        (&raw mut (*this).r).write(
            lambda!(
                {
                    let this_: *mut L = this;
                },
                || -> i32 {
                    return (((*this_).k) + (1));
                }
            )
            .call(),
        );
    }
}
pub unsafe fn make_0(__return: *mut P, mut n: i32) {
    {
        (&raw mut (*__return).w).write(n);
        (&raw mut (*__return).h).write(((n) + (1)));
        {
            let (__field, this) = (&raw mut (*__return).area, __return);
            (__field).write((((*this).w) * ((*this).h)));
        }
        {
            let (__field, this) = (&raw mut (*__return).label, __return);
            (__field).write({
                temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __s = ::std::slice::from_raw_parts(
                        (c"p".as_ptr()),
                        libc::strlen((c"p".as_ptr())),
                    )
                    .to_vec();
                    __s.extend_from_slice(
                        (&(*temporary!(
                            __tmp_1 = ((*this).area)
                                .format_into(&mut std::fmt::NumBuffer::new())
                                .bytes()
                                .map(|__b| __b as libc::c_char)
                                .chain([0])
                                .collect::<Vec<_>>()
                        ))),
                    );
                    __s
                }
            });
        }
        {
            let (__field, this) = (&raw mut (*__return).self_, __return);
            (__field).write(this);
        }
        {
            let (__field, this) = (&raw mut (*__return).t, __return);
            (__field).write(P::twice(LvalueRef::bind((this).cast_const())));
        }
    };
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct H {
    pub p: P,
    pub n: i32,
    pub o: Out,
}
impl H {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        {
            (&raw mut (*&raw mut (*this).p).w).write(n);
            (&raw mut (*&raw mut (*this).p).h).write(2);
            {
                let (__field, this) = (&raw mut (*&raw mut (*this).p).area, &raw mut (*this).p);
                (__field).write((((*this).w) * ((*this).h)));
            }
            {
                let (__field, this) = (&raw mut (*&raw mut (*this).p).label, &raw mut (*this).p);
                (__field).write({
                    temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        let mut __s = ::std::slice::from_raw_parts(
                            (c"p".as_ptr()),
                            libc::strlen((c"p".as_ptr())),
                        )
                        .to_vec();
                        __s.extend_from_slice(
                            (&(*temporary!(
                                __tmp_2 = ((*this).area)
                                    .format_into(&mut std::fmt::NumBuffer::new())
                                    .bytes()
                                    .map(|__b| __b as libc::c_char)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                            ))),
                        );
                        __s
                    }
                });
            }
            {
                let (__field, this) = (&raw mut (*&raw mut (*this).p).self_, &raw mut (*this).p);
                (__field).write(this);
            }
            {
                let (__field, this) = (&raw mut (*&raw mut (*this).p).t, &raw mut (*this).p);
                (__field).write(P::twice(LvalueRef::bind((this).cast_const())));
            }
        };
        (&raw mut (*this).n).write((*this).p.area);
        {
            (&raw mut (*&raw mut (*this).o).x).write((*this).n);
            {
                let (__field, this) = (&raw mut (*&raw mut (*this).o).in_, &raw mut (*this).o);
                {
                    (&raw mut (*__field).a).write((*this).x);
                    {
                        let (__field, this) = (&raw mut (*__field).b, __field);
                        (__field).write((((*this).a) + (1)));
                    }
                };
            }
            {
                let (__field, this) = (&raw mut (*&raw mut (*this).o).in2, &raw mut (*this).o);
                {
                    (&raw mut (*__field).a).write((*this).in_.b);
                    {
                        let (__field, this) = (&raw mut (*__field).b, __field);
                        (__field).write((((*this).a) + (1)));
                    }
                };
            }
            {
                let (__field, this) = (&raw mut (*&raw mut (*this).o).s, &raw mut (*this).o);
                (__field).write((((*this).in_.b) + ((*this).in2.b)));
            }
        };
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<H>) {
        let _a0 = (_a0.as_ptr() as *mut H);
        P::constructor_3(&raw mut (*this).p, RvalueRef::bind(&mut (*_a0).p));
        (&raw mut (*this).n).write((*_a0).n);
        (&raw mut (*this).o).write((*_a0).o);
    }
}
pub unsafe fn sum_1(o: LvalueRef<Const<Out>>) -> i32 {
    let o = (o.as_ptr() as *const Out);
    return (*o).s;
}
pub static mut g_2: libcc2rs::LazyStatic<Out> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let mut __v: Out = ZeroInitialization::zero_init();
        {
            (&raw mut (*&raw mut __v).x).write(5);
            {
                let (__field, this) = (&raw mut (*&raw mut __v).in_, &raw mut __v);
                {
                    (&raw mut (*__field).a).write((*this).x);
                    {
                        let (__field, this) = (&raw mut (*__field).b, __field);
                        (__field).write((((*this).a) + (1)));
                    }
                };
            }
            {
                let (__field, this) = (&raw mut (*&raw mut __v).in2, &raw mut __v);
                {
                    (&raw mut (*__field).a).write((*this).in_.b);
                    {
                        let (__field, this) = (&raw mut (*__field).b, __field);
                        (__field).write((((*this).a) + (1)));
                    }
                };
            }
            {
                let (__field, this) = (&raw mut (*&raw mut __v).s, &raw mut __v);
                (__field).write((((*this).in_.b) + ((*this).in2.b)));
            }
        };
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct M {
    pub z: i32,
}
impl M {
    pub unsafe fn mk(this: LvalueRef<Self>) -> Out {
        let this = (this.as_ptr() as *mut M);
        return {
            let mut __v: Out = ZeroInitialization::zero_init();
            {
                (&raw mut (*&raw mut __v).x).write((*this).z);
                {
                    let (__field, this) = (&raw mut (*&raw mut __v).in_, &raw mut __v);
                    {
                        (&raw mut (*__field).a).write((*this).x);
                        {
                            let (__field, this) = (&raw mut (*__field).b, __field);
                            (__field).write((((*this).a) + (1)));
                        }
                    };
                }
                {
                    let (__field, this) = (&raw mut (*&raw mut __v).in2, &raw mut __v);
                    {
                        (&raw mut (*__field).a).write((*this).in_.b);
                        {
                            let (__field, this) = (&raw mut (*__field).b, __field);
                            (__field).write((((*this).a) + (1)));
                        }
                    };
                }
                {
                    let (__field, this) = (&raw mut (*&raw mut __v).s, &raw mut __v);
                    (__field).write((((*this).in_.b) + ((*this).in2.b)));
                }
            };
            __v
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for M {
    fn default() -> Self {
        unsafe { M { z: 3 } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(p, (P), |p| {
        (&raw mut (*p).w).write(2);
        (&raw mut (*p).h).write(3);
        {
            let (__field, this) = (&raw mut (*p).area, p);
            (__field).write((((*this).w) * ((*this).h)));
        }
        {
            let (__field, this) = (&raw mut (*p).label, p);
            (__field).write({
                temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __s = ::std::slice::from_raw_parts(
                        (c"p".as_ptr()),
                        libc::strlen((c"p".as_ptr())),
                    )
                    .to_vec();
                    __s.extend_from_slice(
                        (&(*temporary!(
                            __tmp_3 = ((*this).area)
                                .format_into(&mut std::fmt::NumBuffer::new())
                                .bytes()
                                .map(|__b| __b as libc::c_char)
                                .chain([0])
                                .collect::<Vec<_>>()
                        ))),
                    );
                    __s
                }
            });
        }
        {
            let (__field, this) = (&raw mut (*p).self_, p);
            (__field).write(this);
        }
        {
            let (__field, this) = (&raw mut (*p).t, p);
            (__field).write(P::twice(LvalueRef::bind((this).cast_const())));
        }
    });
    libc::printf(
        c"%d %s %d %d\n".as_ptr() as *const libc::c_char,
        (p.area),
        ((p.label).as_ptr()),
        (((p.self_) == (&mut p as *mut P)) as i32),
        (p.t),
    );
    object!(q, (P), |q| make_0(q, 4,));
    libc::printf(
        c"%d %s %d\n".as_ptr() as *const libc::c_char,
        (q.area),
        ((q.label).as_ptr()),
        (q.t),
    );
    object!(o, (Out), |o| {
        (&raw mut (*o).x).write(1);
        {
            let (__field, this) = (&raw mut (*o).in_, o);
            {
                (&raw mut (*__field).a).write((*this).x);
                {
                    let (__field, this) = (&raw mut (*__field).b, __field);
                    (__field).write((((*this).a) + (1)));
                }
            };
        }
        {
            let (__field, this) = (&raw mut (*o).in2, o);
            {
                (&raw mut (*__field).a).write((*this).in_.b);
                {
                    let (__field, this) = (&raw mut (*__field).b, __field);
                    (__field).write((((*this).a) + (1)));
                }
            };
        }
        {
            let (__field, this) = (&raw mut (*o).s, o);
            (__field).write((((*this).in_.b) + ((*this).in2.b)));
        }
    });
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        (o.in_.b),
        (o.in2.a),
        (o.in2.b),
        (o.s),
    );
    object!(h, H::constructor_1(5));
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (h.n),
        (h.o.x),
        (h.o.s),
    );
    {
        temporary!(__tmp_4: Out = ZeroInitialization::zero_init());
        temporary!(__tmp_5: Out = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(__tmp_4, {
                    (&raw mut (*&raw mut __tmp_4).x).write(7);
                    {
                        let (__field, this) = (&raw mut (*&raw mut __tmp_4).in_, &raw mut __tmp_4);
                        {
                            (&raw mut (*__field).a).write((*this).x);
                            {
                                let (__field, this) = (&raw mut (*__field).b, __field);
                                (__field).write((((*this).a) + (1)));
                            }
                        };
                    }
                    {
                        let (__field, this) = (&raw mut (*&raw mut __tmp_4).in2, &raw mut __tmp_4);
                        {
                            (&raw mut (*__field).a).write((*this).in_.b);
                            {
                                let (__field, this) = (&raw mut (*__field).b, __field);
                                (__field).write((((*this).a) + (1)));
                            }
                        };
                    }
                    {
                        let (__field, this) = (&raw mut (*&raw mut __tmp_4).s, &raw mut __tmp_4);
                        (__field).write((((*this).in_.b) + ((*this).in2.b)));
                    }
                });
                sum_1(LvalueRef::bind(&mut __tmp_4))
            }),
            ({
                temporary!(__tmp_5, {
                    (&raw mut (*&raw mut __tmp_5).x).write(8);
                    {
                        let (__field, this) = (&raw mut (*&raw mut __tmp_5).in_, &raw mut __tmp_5);
                        {
                            (&raw mut (*__field).a).write((*this).x);
                            {
                                let (__field, this) = (&raw mut (*__field).b, __field);
                                (__field).write((((*this).a) + (1)));
                            }
                        };
                    }
                    {
                        let (__field, this) = (&raw mut (*&raw mut __tmp_5).in2, &raw mut __tmp_5);
                        {
                            (&raw mut (*__field).a).write((*this).in_.b);
                            {
                                let (__field, this) = (&raw mut (*__field).b, __field);
                                (__field).write((((*this).a) + (1)));
                            }
                        };
                    }
                    (&raw mut (*&raw mut __tmp_5).s).write(1);
                });
                sum_1(LvalueRef::bind(&mut __tmp_5))
            }),
        )
    };
    object!(v, (CxxVector<P>), |v| {
        temporary!(__tmp_6: [ P ; 2] = ZeroInitialization::zero_init());
        Constructor::construct((v), ((& mut (CxxInitializerList::new(((temporary!(__tmp_6, { { (&raw mut (*&raw mut (*&raw mut __tmp_6)[0]).w).write(1 ) ;
(&raw mut (*&raw mut (*&raw mut __tmp_6)[0]).h).write(2 ) ;
{ let (__field, this) = (&raw mut (*&raw mut (*&raw mut __tmp_6)[0]).area, &raw mut (*&raw mut __tmp_6)[0]); (__field).write(( ( ( * this ) . w ) * ( ( * this ) . h ) ) ) ;
} { let (__field, this) = (&raw mut (*&raw mut (*&raw mut __tmp_6)[0]).label, &raw mut (*&raw mut __tmp_6)[0]); (__field).write({ temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());{let mut __s = ::std::slice::from_raw_parts((c"p" .as_ptr() ), libc::strlen((c"p" .as_ptr() ))).to_vec(); __s.extend_from_slice((&(*temporary!(__tmp_7 = (( * this ) . area ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() ) ) )); __s} } ) ;
} { let (__field, this) = (&raw mut (*&raw mut (*&raw mut __tmp_6)[0]).self_, &raw mut (*&raw mut __tmp_6)[0]); (__field).write(this ) ;
} { let (__field, this) = (&raw mut (*&raw mut (*&raw mut __tmp_6)[0]).t, &raw mut (*&raw mut __tmp_6)[0]); (__field).write(P::twice ( LvalueRef::bind(( this ) .cast_const() ) , ) ) ;
} } ;
{ (&raw mut (*&raw mut (*&raw mut __tmp_6)[1]).w).write(3 ) ;
(&raw mut (*&raw mut (*&raw mut __tmp_6)[1]).h).write(4 ) ;
{ let (__field, this) = (&raw mut (*&raw mut (*&raw mut __tmp_6)[1]).area, &raw mut (*&raw mut __tmp_6)[1]); (__field).write(( ( ( * this ) . w ) * ( ( * this ) . h ) ) ) ;
} { let (__field, this) = (&raw mut (*&raw mut (*&raw mut __tmp_6)[1]).label, &raw mut (*&raw mut __tmp_6)[1]); (__field).write({ temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());{let mut __s = ::std::slice::from_raw_parts((c"p" .as_ptr() ), libc::strlen((c"p" .as_ptr() ))).to_vec(); __s.extend_from_slice((&(*temporary!(__tmp_8 = (( * this ) . area ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() ) ) )); __s} } ) ;
} { let (__field, this) = (&raw mut (*&raw mut (*&raw mut __tmp_6)[1]).self_, &raw mut (*&raw mut __tmp_6)[1]); (__field).write(this ) ;
} { let (__field, this) = (&raw mut (*&raw mut (*&raw mut __tmp_6)[1]).t, &raw mut (*&raw mut __tmp_6)[1]); (__field).write(P::twice ( LvalueRef::bind(( this ) .cast_const() ) , ) ) ;
} } ;
} )  as *const P )), 2) )).bind_parameter_object(),))
    });
    {
        temporary!(__tmp_9: P = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            (temporary!(__tmp_9, {
                (&raw mut (*&raw mut __tmp_9).w).write(5);
                (&raw mut (*&raw mut __tmp_9).h).write(6);
                {
                    let (__field, this) = (&raw mut (*&raw mut __tmp_9).area, &raw mut __tmp_9);
                    (__field).write((((*this).w) * ((*this).h)));
                }
                {
                    let (__field, this) = (&raw mut (*&raw mut __tmp_9).label, &raw mut __tmp_9);
                    (__field).write({
                        temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            let mut __s = ::std::slice::from_raw_parts(
                                (c"p".as_ptr()),
                                libc::strlen((c"p".as_ptr())),
                            )
                            .to_vec();
                            __s.extend_from_slice(
                                (&(*temporary!(
                                    __tmp_10 = ((*this).area)
                                        .format_into(&mut std::fmt::NumBuffer::new())
                                        .bytes()
                                        .map(|__b| __b as libc::c_char)
                                        .chain([0])
                                        .collect::<Vec<_>>()
                                ))),
                            );
                            __s
                        }
                    });
                }
                {
                    let (__field, this) = (&raw mut (*&raw mut __tmp_9).self_, &raw mut __tmp_9);
                    (__field).write(this);
                }
                {
                    let (__field, this) = (&raw mut (*&raw mut __tmp_9).t, &raw mut __tmp_9);
                    (__field).write(P::twice(LvalueRef::bind((this).cast_const())));
                }
            }))
            .bind_rvalue(),
        )
    };
    {
        let mut __begin1: RandomAccessIterator<P> = (v).begin();
        let mut __end1: RandomAccessIterator<P> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e: *mut P = &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut P));
            libc::printf(
                c"%s ".as_ptr() as *const libc::c_char,
                (((*e).label).as_ptr()),
            );
        }
    }
    object!(l, (L), |l| {
        (&raw mut (*l).k).write(4);
        (&raw mut (*l).f).write(Some(|mut q: i32| -> i32 {
            unsafe {
                return q;
            }
        }));
        {
            let (__field, this) = (&raw mut (*l).r, l);
            (__field).write(
                lambda!(
                    {
                        let this_: *mut L = this;
                    },
                    || -> i32 {
                        return (((*this_).k) + (1));
                    }
                )
                .call(),
            );
        }
    });
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (l.r),
        ((l.f).unwrap()(2)),
    );
    {
        temporary!(__tmp_11: M = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            ((*libcc2rs::LazyStatic::get(&raw mut g_2)).s),
            (M::mk(LvalueRef::bind(&mut (*(temporary!(__tmp_11 = M { z: 3 }))))).s),
        )
    };
    let mut arr: [In; 3] = ZeroInitialization::zero_init();
    {
        {
            (&raw mut (*&raw mut (*&raw mut arr)[0]).a).write(1);
            {
                let (__field, this) = (
                    &raw mut (*&raw mut (*&raw mut arr)[0]).b,
                    &raw mut (*&raw mut arr)[0],
                );
                (__field).write((((*this).a) + (1)));
            }
        };
        (&raw mut (*&raw mut arr)[1]).write(In { a: 2, b: 9 });
        for __tmp_12 in 2..3 {
            {
                (&raw mut (*&raw mut (*&raw mut arr)[__tmp_12]).a).write(0_i32);
                {
                    let (__field, this) = (
                        &raw mut (*&raw mut (*&raw mut arr)[__tmp_12]).b,
                        &raw mut (*&raw mut arr)[__tmp_12],
                    );
                    (__field).write((((*this).a) + (1)));
                }
            };
        }
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (arr[(0) as usize].b),
        (arr[(1) as usize].b),
        (arr[(2) as usize].b),
    );
    let mut np: *mut P = {
        let __p: *mut P = Box::leak(Box::new(<P>::zero_init()));
        {
            (&raw mut (*__p).w).write(7);
            (&raw mut (*__p).h).write(8);
            {
                let (__field, this) = (&raw mut (*__p).area, __p);
                (__field).write((((*this).w) * ((*this).h)));
            }
            {
                let (__field, this) = (&raw mut (*__p).label, __p);
                (__field).write({
                    temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        let mut __s = ::std::slice::from_raw_parts(
                            (c"p".as_ptr()),
                            libc::strlen((c"p".as_ptr())),
                        )
                        .to_vec();
                        __s.extend_from_slice(
                            (&(*temporary!(
                                __tmp_13 = ((*this).area)
                                    .format_into(&mut std::fmt::NumBuffer::new())
                                    .bytes()
                                    .map(|__b| __b as libc::c_char)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                            ))),
                        );
                        __s
                    }
                });
            }
            {
                let (__field, this) = (&raw mut (*__p).self_, __p);
                (__field).write(this);
            }
            {
                let (__field, this) = (&raw mut (*__p).t, __p);
                (__field).write(P::twice(LvalueRef::bind((this).cast_const())));
            }
        };
        __p
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((*np).area),
        ((((*np).self_) == (np)) as i32),
    );
    {
        let __p = np;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    object!(i, In::constructor_1());
    i = {
        let mut __v: In = ZeroInitialization::zero_init();
        {
            (&raw mut (*&raw mut __v).a).write(41);
            {
                let (__field, this) = (&raw mut (*&raw mut __v).b, &raw mut __v);
                (__field).write((((*this).a) + (1)));
            }
        };
        __v
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (i.b));
    return 0;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        P::constructor_3(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut g_2);
}
