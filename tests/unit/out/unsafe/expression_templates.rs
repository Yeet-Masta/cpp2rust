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
pub struct Expr_V_ {
    __empty: u8,
}
impl Expr_V_ {
    pub unsafe fn self_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<V>> {
        let this = (this.as_ptr() as *const Expr_V_);
        return LvalueRef::bind(&(*(derived_ptr!(this, V, __base) as *const V)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Expr_Add_V__V__ {
    __empty: u8,
}
impl Expr_Add_V__V__ {
    pub unsafe fn self_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Add_V__V_>> {
        let this = (this.as_ptr() as *const Expr_Add_V__V__);
        return LvalueRef::bind(&(*(derived_ptr!(this, Add_V__V_, __base) as *const Add_V__V_)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Expr_Add_Add_V__V___V__ {
    __empty: u8,
}
impl Expr_Add_Add_V__V___V__ {
    pub unsafe fn self_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Add_Add_V__V___V_>> {
        let this = (this.as_ptr() as *const Expr_Add_Add_V__V___V__);
        return LvalueRef::bind(
            &(*(derived_ptr!(this, Add_Add_V__V___V_, __base) as *const Add_Add_V__V___V_)),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Expr_Add_V__Add_V__V___ {
    __empty: u8,
}
impl Expr_Add_V__Add_V__V___ {
    pub unsafe fn self_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Add_V__Add_V__V__>> {
        let this = (this.as_ptr() as *const Expr_Add_V__Add_V__V___);
        return LvalueRef::bind(
            &(*(derived_ptr!(this, Add_V__Add_V__V__, __base) as *const Add_V__Add_V__V__)),
        );
    }
}
impl V {
    pub unsafe fn constructor_2_1(this: *mut Self, e: LvalueRef<Const<Expr_Add_V__V__>>) {
        let e = (e.as_ptr() as *const Expr_Add_V__V__);
        (&raw mut (*this).__base).write(<Expr_V_>::default());
        (&raw mut (*this).x).write([0_f64; 2]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (2)) {
                'for_body: {
                    (*this).x[(i) as usize] = Add_V__V_::at(
                        LvalueRef::bind(
                            &raw const (*((Expr_Add_V__V__::self_(LvalueRef::bind(&raw const (*e))))
                                .as_ptr()
                                as *const Add_V__V_)),
                        ),
                        i,
                    );
                }
                i.prefix_inc();
            }
        }
    }
}
impl V {
    pub unsafe fn constructor_2_2(this: *mut Self, e: LvalueRef<Const<Expr_Add_Add_V__V___V__>>) {
        let e = (e.as_ptr() as *const Expr_Add_Add_V__V___V__);
        (&raw mut (*this).__base).write(<Expr_V_>::default());
        (&raw mut (*this).x).write([0_f64; 2]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (2)) {
                'for_body: {
                    (*this).x[(i) as usize] = Add_Add_V__V___V_::at(
                        LvalueRef::bind(
                            &raw const (*((Expr_Add_Add_V__V___V__::self_(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr()
                                as *const Add_Add_V__V___V_)),
                        ),
                        i,
                    );
                }
                i.prefix_inc();
            }
        }
    }
}
impl V {
    pub unsafe fn constructor_2_3(this: *mut Self, e: LvalueRef<Const<Expr_Add_V__Add_V__V___>>) {
        let e = (e.as_ptr() as *const Expr_Add_V__Add_V__V___);
        (&raw mut (*this).__base).write(<Expr_V_>::default());
        (&raw mut (*this).x).write([0_f64; 2]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (2)) {
                'for_body: {
                    (*this).x[(i) as usize] = Add_V__Add_V__V__::at(
                        LvalueRef::bind(
                            &raw const (*((Expr_Add_V__Add_V__V___::self_(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr()
                                as *const Add_V__Add_V__V__)),
                        ),
                        i,
                    );
                }
                i.prefix_inc();
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct V {
    pub __base: Expr_V_,
    pub x: [f64; 2],
}
impl Upcast<Expr_V_> for V {
    unsafe fn upcast(__p: *mut V) -> *mut Expr_V_ {
        (base_ptr!(__p, __base) as *mut Expr_V_)
    }
}
impl Downcast<V> for Expr_V_ {
    unsafe fn downcast(__p: *mut Expr_V_) -> *mut V {
        (derived_ptr!(__p, V, __base) as *mut V)
    }
}
impl V {
    pub unsafe fn constructor_1(this: *mut Self, mut a: f64, mut b: f64) {
        (&raw mut (*this).__base).write(<Expr_V_>::default());
        (&raw mut (*this).x).write([a, b]);
    }
    pub unsafe fn at(this: LvalueRef<Const<Self>>, mut i: i32) -> f64 {
        let this = (this.as_ptr() as *const V);
        return (*this).x[(i) as usize];
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Add_V__V_ {
    pub __base: Expr_Add_V__V__,
    pub l: *const V,
    pub r: *const V,
}
impl Upcast<Expr_Add_V__V__> for Add_V__V_ {
    unsafe fn upcast(__p: *mut Add_V__V_) -> *mut Expr_Add_V__V__ {
        (base_ptr!(__p, __base) as *mut Expr_Add_V__V__)
    }
}
impl Downcast<Add_V__V_> for Expr_Add_V__V__ {
    unsafe fn downcast(__p: *mut Expr_Add_V__V__) -> *mut Add_V__V_ {
        (derived_ptr!(__p, Add_V__V_, __base) as *mut Add_V__V_)
    }
}
impl Add_V__V_ {
    pub unsafe fn constructor_1(this: *mut Self, l: LvalueRef<Const<V>>, r: LvalueRef<Const<V>>) {
        let l = (l.as_ptr() as *const V);
        let r = (r.as_ptr() as *const V);
        (&raw mut (*this).__base).write(<Expr_Add_V__V__>::default());
        (&raw mut (*this).l).write(l);
        (&raw mut (*this).r).write(r);
    }
    pub unsafe fn at(this: LvalueRef<Const<Self>>, mut i: i32) -> f64 {
        let this = (this.as_ptr() as *const Add_V__V_);
        return ((V::at(LvalueRef::bind(&raw const (*(*this).l)), i))
            + (V::at(LvalueRef::bind(&raw const (*(*this).r)), i)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Add_Add_V__V___V_ {
    pub __base: Expr_Add_Add_V__V___V__,
    pub l: *const Add_V__V_,
    pub r: *const V,
}
impl Upcast<Expr_Add_Add_V__V___V__> for Add_Add_V__V___V_ {
    unsafe fn upcast(__p: *mut Add_Add_V__V___V_) -> *mut Expr_Add_Add_V__V___V__ {
        (base_ptr!(__p, __base) as *mut Expr_Add_Add_V__V___V__)
    }
}
impl Downcast<Add_Add_V__V___V_> for Expr_Add_Add_V__V___V__ {
    unsafe fn downcast(__p: *mut Expr_Add_Add_V__V___V__) -> *mut Add_Add_V__V___V_ {
        (derived_ptr!(__p, Add_Add_V__V___V_, __base) as *mut Add_Add_V__V___V_)
    }
}
impl Add_Add_V__V___V_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        l: LvalueRef<Const<Add_V__V_>>,
        r: LvalueRef<Const<V>>,
    ) {
        let l = (l.as_ptr() as *const Add_V__V_);
        let r = (r.as_ptr() as *const V);
        (&raw mut (*this).__base).write(<Expr_Add_Add_V__V___V__>::default());
        (&raw mut (*this).l).write(l);
        (&raw mut (*this).r).write(r);
    }
    pub unsafe fn at(this: LvalueRef<Const<Self>>, mut i: i32) -> f64 {
        let this = (this.as_ptr() as *const Add_Add_V__V___V_);
        return ((Add_V__V_::at(LvalueRef::bind(&raw const (*(*this).l)), i))
            + (V::at(LvalueRef::bind(&raw const (*(*this).r)), i)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Add_V__Add_V__V__ {
    pub __base: Expr_Add_V__Add_V__V___,
    pub l: *const V,
    pub r: *const Add_V__V_,
}
impl Upcast<Expr_Add_V__Add_V__V___> for Add_V__Add_V__V__ {
    unsafe fn upcast(__p: *mut Add_V__Add_V__V__) -> *mut Expr_Add_V__Add_V__V___ {
        (base_ptr!(__p, __base) as *mut Expr_Add_V__Add_V__V___)
    }
}
impl Downcast<Add_V__Add_V__V__> for Expr_Add_V__Add_V__V___ {
    unsafe fn downcast(__p: *mut Expr_Add_V__Add_V__V___) -> *mut Add_V__Add_V__V__ {
        (derived_ptr!(__p, Add_V__Add_V__V__, __base) as *mut Add_V__Add_V__V__)
    }
}
impl Add_V__Add_V__V__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        l: LvalueRef<Const<V>>,
        r: LvalueRef<Const<Add_V__V_>>,
    ) {
        let l = (l.as_ptr() as *const V);
        let r = (r.as_ptr() as *const Add_V__V_);
        (&raw mut (*this).__base).write(<Expr_Add_V__Add_V__V___>::default());
        (&raw mut (*this).l).write(l);
        (&raw mut (*this).r).write(r);
    }
    pub unsafe fn at(this: LvalueRef<Const<Self>>, mut i: i32) -> f64 {
        let this = (this.as_ptr() as *const Add_V__Add_V__V__);
        return ((V::at(LvalueRef::bind(&raw const (*(*this).l)), i))
            + (Add_V__V_::at(LvalueRef::bind(&raw const (*(*this).r)), i)));
    }
}
pub unsafe fn operator_add_0(
    l: LvalueRef<Const<Expr_V_>>,
    r: LvalueRef<Const<Expr_V_>>,
) -> Add_V__V_ {
    let l = (l.as_ptr() as *const Expr_V_);
    let r = (r.as_ptr() as *const Expr_V_);
    return {
        let mut __v: Add_V__V_ = ZeroInitialization::zero_init();
        Add_V__V_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(
                ((Expr_V_::self_(LvalueRef::bind(&raw const (*l)))).as_ptr() as *const V),
            ),
            LvalueRef::bind(
                ((Expr_V_::self_(LvalueRef::bind(&raw const (*r)))).as_ptr() as *const V),
            ),
        );
        __v
    };
}
pub unsafe fn operator_add_1(
    l: LvalueRef<Const<Expr_Add_V__V__>>,
    r: LvalueRef<Const<Expr_V_>>,
) -> Add_Add_V__V___V_ {
    let l = (l.as_ptr() as *const Expr_Add_V__V__);
    let r = (r.as_ptr() as *const Expr_V_);
    return {
        let mut __v: Add_Add_V__V___V_ = ZeroInitialization::zero_init();
        Add_Add_V__V___V_::constructor_1(
            &raw mut __v,
            LvalueRef::bind(
                ((Expr_Add_V__V__::self_(LvalueRef::bind(&raw const (*l)))).as_ptr()
                    as *const Add_V__V_),
            ),
            LvalueRef::bind(
                ((Expr_V_::self_(LvalueRef::bind(&raw const (*r)))).as_ptr() as *const V),
            ),
        );
        __v
    };
}
pub unsafe fn operator_add_2(
    l: LvalueRef<Const<Expr_V_>>,
    r: LvalueRef<Const<Expr_Add_V__V__>>,
) -> Add_V__Add_V__V__ {
    let l = (l.as_ptr() as *const Expr_V_);
    let r = (r.as_ptr() as *const Expr_Add_V__V__);
    return {
        let mut __v: Add_V__Add_V__V__ = ZeroInitialization::zero_init();
        Add_V__Add_V__V__::constructor_1(
            &raw mut __v,
            LvalueRef::bind(
                ((Expr_V_::self_(LvalueRef::bind(&raw const (*l)))).as_ptr() as *const V),
            ),
            LvalueRef::bind(
                ((Expr_Add_V__V__::self_(LvalueRef::bind(&raw const (*r)))).as_ptr()
                    as *const Add_V__V_),
            ),
        );
        __v
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, V::constructor_1(1_f64, 2_f64));
    object!(b, V::constructor_1(3_f64, 4_f64));
    object!(c, (V), |c| {
        temporary!(__tmp_0: Add_V__V_ = ZeroInitialization::zero_init());
        V::constructor_2_1(
            c,
            LvalueRef::bind(
                &(*(temporary!(
                    __tmp_0 = ({
                        let _l: *const Expr_V_ = &a.__base;
                        operator_add_0(LvalueRef::bind(_l), LvalueRef::bind(&b.__base))
                    })
                )))
                .__base,
            ),
        )
    });
    libc::printf(
        c"%g %g\n".as_ptr() as *const libc::c_char,
        (c.x[(0) as usize]),
        (c.x[(1) as usize]),
    );
    object!(d, (V), |d| {
        temporary!(__tmp_2: Add_V__V_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: Add_Add_V__V___V_ = ZeroInitialization::zero_init());
        V::constructor_2_2(
            d,
            LvalueRef::bind(
                &(*(temporary!(
                    __tmp_1 = ({
                        let _l: *const Expr_Add_V__V__ = &(*(temporary!(
                            __tmp_2 = ({
                                let _l: *const Expr_V_ = &a.__base;
                                operator_add_0(LvalueRef::bind(_l), LvalueRef::bind(&b.__base))
                            })
                        )))
                        .__base;
                        operator_add_1(LvalueRef::bind(_l), LvalueRef::bind(&c.__base))
                    })
                )))
                .__base,
            ),
        )
    });
    libc::printf(
        c"%g %g\n".as_ptr() as *const libc::c_char,
        (d.x[(0) as usize]),
        (d.x[(1) as usize]),
    );
    object!(e, (V), |e| {
        temporary!(__tmp_4: Add_V__V_ = ZeroInitialization::zero_init());
        temporary!(__tmp_3: Add_V__Add_V__V__ = ZeroInitialization::zero_init());
        V::constructor_2_3(
            e,
            LvalueRef::bind(
                &(*(temporary!(
                    __tmp_3 = ({
                        let _l: *const Expr_V_ = &a.__base;
                        operator_add_2(
                            LvalueRef::bind(_l),
                            LvalueRef::bind(
                                &(*(temporary!(
                                    __tmp_4 = ({
                                        let _l: *const Expr_V_ = &b.__base;
                                        operator_add_0(
                                            LvalueRef::bind(_l),
                                            LvalueRef::bind(&c.__base),
                                        )
                                    })
                                )))
                                .__base,
                            ),
                        )
                    })
                )))
                .__base,
            ),
        )
    });
    libc::printf(
        c"%g\n".as_ptr() as *const libc::c_char,
        (V::at(LvalueRef::bind(&raw const e), 1)),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
