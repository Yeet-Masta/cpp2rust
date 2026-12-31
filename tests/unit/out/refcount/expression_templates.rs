extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Expr_V_ {}
impl Expr_V_ {
    pub fn self_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<V>> {
        let this = this.const_cast();
        return LvalueRef::bind(((this).clone()).derived_ptr::<V>(offset_of_field!(V, __base)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Expr_Add_V__V__ {}
impl Expr_Add_V__V__ {
    pub fn self_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Add_V__V_>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ((this).clone()).derived_ptr::<Add_V__V_>(offset_of_field!(Add_V__V_, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Expr_Add_Add_V__V___V__ {}
impl Expr_Add_Add_V__V___V__ {
    pub fn self_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Add_Add_V__V___V_>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ((this).clone())
                .derived_ptr::<Add_Add_V__V___V_>(offset_of_field!(Add_Add_V__V___V_, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Expr_Add_V__Add_V__V___ {}
impl Expr_Add_V__Add_V__V___ {
    pub fn self_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Add_V__Add_V__V__>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ((this).clone())
                .derived_ptr::<Add_V__Add_V__V__>(offset_of_field!(Add_V__Add_V__V__, __base)),
        );
    }
}
impl V {
    pub fn constructor_2_1(this: Ptr<Self>, e: LvalueRef<Const<Expr_Add_V__V__>>) {
        let e = e.const_cast();
        field!(this, __base).write(<Expr_V_>::default());
        field!(this, x).write((0..2).map(|_| 0_f64).collect::<Box<[f64]>>());
        {
            let mut i: i32 = 0;
            'loop_: while (i < 2) {
                'for_body: {
                    let __rhs = ({
                        Add_V__V_::at(
                            LvalueRef::bind(
                                ({ Expr_Add_V__V__::self_(LvalueRef::bind((e).clone())) })
                                    .const_cast(),
                            ),
                            i,
                        )
                    });
                    array_elem!(this, x, i).write(__rhs);
                }
                i.prefix_inc();
            }
        }
    }
}
impl V {
    pub fn constructor_2_2(this: Ptr<Self>, e: LvalueRef<Const<Expr_Add_Add_V__V___V__>>) {
        let e = e.const_cast();
        field!(this, __base).write(<Expr_V_>::default());
        field!(this, x).write((0..2).map(|_| 0_f64).collect::<Box<[f64]>>());
        {
            let mut i: i32 = 0;
            'loop_: while (i < 2) {
                'for_body: {
                    let __rhs = ({
                        Add_Add_V__V___V_::at(
                            LvalueRef::bind(
                                ({ Expr_Add_Add_V__V___V__::self_(LvalueRef::bind((e).clone())) })
                                    .const_cast(),
                            ),
                            i,
                        )
                    });
                    array_elem!(this, x, i).write(__rhs);
                }
                i.prefix_inc();
            }
        }
    }
}
impl V {
    pub fn constructor_2_3(this: Ptr<Self>, e: LvalueRef<Const<Expr_Add_V__Add_V__V___>>) {
        let e = e.const_cast();
        field!(this, __base).write(<Expr_V_>::default());
        field!(this, x).write((0..2).map(|_| 0_f64).collect::<Box<[f64]>>());
        {
            let mut i: i32 = 0;
            'loop_: while (i < 2) {
                'for_body: {
                    let __rhs = ({
                        Add_V__Add_V__V__::at(
                            LvalueRef::bind(
                                ({ Expr_Add_V__Add_V__V___::self_(LvalueRef::bind((e).clone())) })
                                    .const_cast(),
                            ),
                            i,
                        )
                    });
                    array_elem!(this, x, i).write(__rhs);
                }
                i.prefix_inc();
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct V {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Expr_V_,
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(2)]
    pub x: Box<[f64]>,
}
impl Upcast<Expr_V_> for V {
    fn upcast(__p: Ptr<V>) -> Ptr<Expr_V_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<V> for Expr_V_ {
    fn downcast(__p: Ptr<Expr_V_>) -> Ptr<V> {
        (__p).map_non_null(|__p| __p.derived_ptr::<V>(offset_of_field!(V, __base)))
    }
}
impl V {
    pub fn constructor_1(this: Ptr<Self>, mut a: f64, mut b: f64) {
        field!(this, __base).write(<Expr_V_>::default());
        field!(this, x).write(Box::<[_]>::from([a, b]));
    }
    pub fn at(this: LvalueRef<Const<Self>>, mut i: i32) -> f64 {
        let this = this.const_cast();
        return (array_elem!(this, x, i).read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Add_V__V_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Expr_Add_V__V__,
    #[offset(0)]
    #[byte_size(8)]
    pub l: Ptr<V>,
    #[offset(8)]
    #[byte_size(8)]
    pub r: Ptr<V>,
}
impl Upcast<Expr_Add_V__V__> for Add_V__V_ {
    fn upcast(__p: Ptr<Add_V__V_>) -> Ptr<Expr_Add_V__V__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Add_V__V_> for Expr_Add_V__V__ {
    fn downcast(__p: Ptr<Expr_Add_V__V__>) -> Ptr<Add_V__V_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Add_V__V_>(offset_of_field!(Add_V__V_, __base)))
    }
}
impl Add_V__V_ {
    pub fn constructor_1(this: Ptr<Self>, l: LvalueRef<Const<V>>, r: LvalueRef<Const<V>>) {
        let l = l.const_cast();
        let r = r.const_cast();
        field!(this, __base).write(<Expr_Add_V__V__>::default());
        field!(this, l).write((l).clone());
        field!(this, r).write((r).clone());
    }
    pub fn at(this: LvalueRef<Const<Self>>, mut i: i32) -> f64 {
        let this = this.const_cast();
        return ({ ({ V::at(LvalueRef::bind((this.with(|__s| __s.l.clone())).clone()), i) }) } + {
            ({ V::at(LvalueRef::bind((this.with(|__s| __s.r.clone())).clone()), i) })
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Add_Add_V__V___V_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Expr_Add_Add_V__V___V__,
    #[offset(0)]
    #[byte_size(8)]
    pub l: Ptr<Add_V__V_>,
    #[offset(8)]
    #[byte_size(8)]
    pub r: Ptr<V>,
}
impl Upcast<Expr_Add_Add_V__V___V__> for Add_Add_V__V___V_ {
    fn upcast(__p: Ptr<Add_Add_V__V___V_>) -> Ptr<Expr_Add_Add_V__V___V__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Add_Add_V__V___V_> for Expr_Add_Add_V__V___V__ {
    fn downcast(__p: Ptr<Expr_Add_Add_V__V___V__>) -> Ptr<Add_Add_V__V___V_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<Add_Add_V__V___V_>(offset_of_field!(Add_Add_V__V___V_, __base))
        })
    }
}
impl Add_Add_V__V___V_ {
    pub fn constructor_1(this: Ptr<Self>, l: LvalueRef<Const<Add_V__V_>>, r: LvalueRef<Const<V>>) {
        let l = l.const_cast();
        let r = r.const_cast();
        field!(this, __base).write(<Expr_Add_Add_V__V___V__>::default());
        field!(this, l).write((l).clone());
        field!(this, r).write((r).clone());
    }
    pub fn at(this: LvalueRef<Const<Self>>, mut i: i32) -> f64 {
        let this = this.const_cast();
        return ({
            ({ Add_V__V_::at(LvalueRef::bind((this.with(|__s| __s.l.clone())).clone()), i) })
        } + { ({ V::at(LvalueRef::bind((this.with(|__s| __s.r.clone())).clone()), i) }) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Add_V__Add_V__V__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Expr_Add_V__Add_V__V___,
    #[offset(0)]
    #[byte_size(8)]
    pub l: Ptr<V>,
    #[offset(8)]
    #[byte_size(8)]
    pub r: Ptr<Add_V__V_>,
}
impl Upcast<Expr_Add_V__Add_V__V___> for Add_V__Add_V__V__ {
    fn upcast(__p: Ptr<Add_V__Add_V__V__>) -> Ptr<Expr_Add_V__Add_V__V___> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Add_V__Add_V__V__> for Expr_Add_V__Add_V__V___ {
    fn downcast(__p: Ptr<Expr_Add_V__Add_V__V___>) -> Ptr<Add_V__Add_V__V__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<Add_V__Add_V__V__>(offset_of_field!(Add_V__Add_V__V__, __base))
        })
    }
}
impl Add_V__Add_V__V__ {
    pub fn constructor_1(this: Ptr<Self>, l: LvalueRef<Const<V>>, r: LvalueRef<Const<Add_V__V_>>) {
        let l = l.const_cast();
        let r = r.const_cast();
        field!(this, __base).write(<Expr_Add_V__Add_V__V___>::default());
        field!(this, l).write((l).clone());
        field!(this, r).write((r).clone());
    }
    pub fn at(this: LvalueRef<Const<Self>>, mut i: i32) -> f64 {
        let this = this.const_cast();
        return ({ ({ V::at(LvalueRef::bind((this.with(|__s| __s.l.clone())).clone()), i) }) } + {
            ({ Add_V__V_::at(LvalueRef::bind((this.with(|__s| __s.r.clone())).clone()), i) })
        });
    }
}
pub fn operator_add_0(l: LvalueRef<Const<Expr_V_>>, r: LvalueRef<Const<Expr_V_>>) -> Add_V__V_ {
    let l = l.const_cast();
    let r = r.const_cast();
    return {
        let __v: Value<Add_V__V_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Add_V__V_::constructor_1(
            __v.as_pointer(),
            LvalueRef::bind(({ Expr_V_::self_(LvalueRef::bind((l).clone())) }).const_cast()),
            LvalueRef::bind(({ Expr_V_::self_(LvalueRef::bind((r).clone())) }).const_cast()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_add_1(
    l: LvalueRef<Const<Expr_Add_V__V__>>,
    r: LvalueRef<Const<Expr_V_>>,
) -> Add_Add_V__V___V_ {
    let l = l.const_cast();
    let r = r.const_cast();
    return {
        let __v: Value<Add_Add_V__V___V_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Add_Add_V__V___V_::constructor_1(
            __v.as_pointer(),
            LvalueRef::bind(
                ({ Expr_Add_V__V__::self_(LvalueRef::bind((l).clone())) }).const_cast(),
            ),
            LvalueRef::bind(({ Expr_V_::self_(LvalueRef::bind((r).clone())) }).const_cast()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_add_2(
    l: LvalueRef<Const<Expr_V_>>,
    r: LvalueRef<Const<Expr_Add_V__V__>>,
) -> Add_V__Add_V__V__ {
    let l = l.const_cast();
    let r = r.const_cast();
    return {
        let __v: Value<Add_V__Add_V__V__> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Add_V__Add_V__V__::constructor_1(
            __v.as_pointer(),
            LvalueRef::bind(({ Expr_V_::self_(LvalueRef::bind((l).clone())) }).const_cast()),
            LvalueRef::bind(
                ({ Expr_Add_V__V__::self_(LvalueRef::bind((r).clone())) }).const_cast(),
            ),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, V::constructor_1(1_f64, 2_f64));
    object!(b, V::constructor_1(3_f64, 4_f64));
    object!(c, (V), |c| {
        temporary!(__tmp_1: Value<Add_V__V_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        V::constructor_2_1(
            c.clone(),
            LvalueRef::bind(
                (match temporary!(
                    __tmp_1 = Rc::new(RefCell::new(
                        ({
                            operator_add_0(
                                LvalueRef::bind(field_ptr!(a.as_pointer(), __base)),
                                LvalueRef::bind(field_ptr!(b.as_pointer(), __base)),
                            )
                        })
                    ))
                ) {
                    __tmp_0 => field_ptr!(__tmp_0, __base),
                }),
            ),
        )
    });
    printf!(
        b"%g %g\n",
        (array_elem!(c.as_pointer(), x, 0).read()),
        (array_elem!(c.as_pointer(), x, 1).read())
    );
    object!(d, (V), |d| {
        temporary!(__tmp_5: Value<Add_V__V_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Add_Add_V__V___V_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        V::constructor_2_2(
            d.clone(),
            LvalueRef::bind(
                (match temporary!(
                    __tmp_3 = Rc::new(RefCell::new(
                        ({
                            operator_add_1(
                                LvalueRef::bind(
                                    (match temporary!(
                                        __tmp_5 = Rc::new(RefCell::new(
                                            ({
                                                operator_add_0(
                                                    LvalueRef::bind(field_ptr!(
                                                        a.as_pointer(),
                                                        __base
                                                    )),
                                                    LvalueRef::bind(field_ptr!(
                                                        b.as_pointer(),
                                                        __base
                                                    )),
                                                )
                                            })
                                        ))
                                    ) {
                                        __tmp_4 => field_ptr!(__tmp_4, __base),
                                    }),
                                ),
                                LvalueRef::bind(field_ptr!(c.as_pointer(), __base)),
                            )
                        })
                    ))
                ) {
                    __tmp_2 => field_ptr!(__tmp_2, __base),
                }),
            ),
        )
    });
    printf!(
        b"%g %g\n",
        (array_elem!(d.as_pointer(), x, 0).read()),
        (array_elem!(d.as_pointer(), x, 1).read())
    );
    object!(e, (V), |e| {
        temporary!(__tmp_9: Value<Add_V__V_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<Add_V__Add_V__V__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        V::constructor_2_3(
            e.clone(),
            LvalueRef::bind(
                (match temporary!(
                    __tmp_7 = Rc::new(RefCell::new(
                        ({
                            operator_add_2(
                                LvalueRef::bind(field_ptr!(a.as_pointer(), __base)),
                                LvalueRef::bind(
                                    (match temporary!(
                                        __tmp_9 = Rc::new(RefCell::new(
                                            ({
                                                operator_add_0(
                                                    LvalueRef::bind(field_ptr!(
                                                        b.as_pointer(),
                                                        __base
                                                    )),
                                                    LvalueRef::bind(field_ptr!(
                                                        c.as_pointer(),
                                                        __base
                                                    )),
                                                )
                                            })
                                        ))
                                    ) {
                                        __tmp_8 => field_ptr!(__tmp_8, __base),
                                    }),
                                ),
                            )
                        })
                    ))
                ) {
                    __tmp_6 => field_ptr!(__tmp_6, __base),
                }),
            ),
        )
    });
    printf!(b"%g\n", ({ V::at(LvalueRef::bind(e.as_pointer()), 1,) }));
    0
}
pub fn __cpp2rust_init_globals() {}
