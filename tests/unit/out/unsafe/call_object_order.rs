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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct I {
    pub v: i32,
}
impl I {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<I>>) {
        let o = (o.as_ptr() as *const I);
        (&raw mut (*this).v).write((*o).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct C {
    pub v: i32,
}
impl C {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<C>>) {
        let o = (o.as_ptr() as *const C);
        (&raw mut (*this).v).write((*o).v);
    }
}
impl Destructible for C {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut C);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct B {
    pub base: i32,
}
impl B {
    pub unsafe fn f(this: LvalueRef<Self>, i: ParameterObject<I>, mut k: i32) -> i32 {
        let i = (i.as_ptr() as *mut I);
        let this = (this.as_ptr() as *mut B);
        return ((((*this).base) + ((*i).v)) + (k));
    }
    pub unsafe fn g(this: LvalueRef<Self>, i: ParameterObject<C>, k: LvalueRef<Const<i32>>) -> i32 {
        let i = (i.as_ptr() as *mut C);
        let this = (this.as_ptr() as *mut B);
        let k = (k.as_ptr() as *const i32);
        return ((((*this).base) + ((*i).v)) + (*k));
    }
    pub unsafe fn h(this: LvalueRef<Self>, i: LvalueRef<Const<I>>) -> i32 {
        let this = (this.as_ptr() as *mut B);
        let i = (i.as_ptr() as *const I);
        return (((*this).base) + ((*i).v));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct D {
    pub __base: B,
}
impl Upcast<B> for D {
    unsafe fn upcast(__p: *mut D) -> *mut B {
        (base_ptr!(__p, __base) as *mut B)
    }
}
impl Downcast<D> for B {
    unsafe fn downcast(__p: *mut B) -> *mut D {
        (derived_ptr!(__p, D, __base) as *mut D)
    }
}
pub unsafe fn rb_0(mut b: *mut B) -> *mut B {
    libc::printf(c"r ".as_ptr() as *const libc::c_char);
    return b;
}
pub unsafe fn rd_1(mut b: *mut D) -> *mut D {
    libc::printf(c"r ".as_ptr() as *const libc::c_char);
    return b;
}
pub unsafe fn rr_2(b: LvalueRef<B>) -> LvalueRef<B> {
    let b = (b.as_ptr() as *mut B);
    libc::printf(c"r ".as_ptr() as *const libc::c_char);
    return LvalueRef::bind(b);
}
pub unsafe fn a_3(mut x: i32) -> i32 {
    libc::printf(c"a%d ".as_ptr() as *const libc::c_char, (x));
    return x;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut b: B = B { base: 1 };
    let mut d: D = <D>::default();
    d.__base.base = 2;
    {
        temporary!(__tmp_0: I = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                let __object = &raw mut (*rb_0((&mut b as *mut B)));
                temporary!(__tmp_0, I::constructor_1(&raw mut __tmp_0, a_3(3,)));
                let _k: i32 = a_3(4);
                B::f(
                    LvalueRef::bind(__object),
                    ParameterObject::bind(&mut __tmp_0),
                    _k,
                )
            }),
        )
    };
    {
        temporary!(__tmp_1: C = ZeroInitialization::zero_init());
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                let __object = &raw mut (*rb_0((&mut b as *mut B)));
                temporary!(__tmp_1, C::constructor_1(&raw mut __tmp_1, a_3(3,)));
                temporary!(__tmp_2 = a_3(4,));
                B::g(
                    LvalueRef::bind(__object),
                    ParameterObject::bind(&mut __tmp_1),
                    LvalueRef::bind(&mut __tmp_2),
                )
            }),
        )
    };
    {
        temporary!(__tmp_3: I = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                let __object = &raw mut (*rb_0((&mut b as *mut B)));
                temporary!(__tmp_3, I::constructor_1(&raw mut __tmp_3, a_3(3,)));
                B::h(LvalueRef::bind(__object), LvalueRef::bind(&mut __tmp_3))
            }),
        )
    };
    {
        temporary!(__tmp_4: I = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                let __object = &raw mut (*rd_1((&mut d as *mut D))).__base;
                temporary!(__tmp_4, I::constructor_1(&raw mut __tmp_4, a_3(3,)));
                let _k: i32 = a_3(4);
                B::f(
                    LvalueRef::bind(__object),
                    ParameterObject::bind(&mut __tmp_4),
                    _k,
                )
            }),
        )
    };
    {
        temporary!(__tmp_5: C = ZeroInitialization::zero_init());
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                let __object = &raw mut (*rd_1((&mut d as *mut D))).__base;
                temporary!(__tmp_5, C::constructor_1(&raw mut __tmp_5, a_3(3,)));
                temporary!(__tmp_6 = a_3(4,));
                B::g(
                    LvalueRef::bind(__object),
                    ParameterObject::bind(&mut __tmp_5),
                    LvalueRef::bind(&mut __tmp_6),
                )
            }),
        )
    };
    {
        temporary!(__tmp_7: I = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                let __object = &raw mut (*rd_1((&mut d as *mut D))).__base;
                temporary!(__tmp_7, I::constructor_1(&raw mut __tmp_7, a_3(3,)));
                B::h(LvalueRef::bind(__object), LvalueRef::bind(&mut __tmp_7))
            }),
        )
    };
    {
        temporary!(__tmp_8: C = ZeroInitialization::zero_init());
        temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                let __object = &raw mut (*((rr_2(LvalueRef::bind(&mut b))).as_ptr() as *mut B));
                temporary!(__tmp_8, C::constructor_1(&raw mut __tmp_8, a_3(3,)));
                temporary!(__tmp_9 = a_3(4,));
                B::g(
                    LvalueRef::bind(__object),
                    ParameterObject::bind(&mut __tmp_8),
                    LvalueRef::bind(&mut __tmp_9),
                )
            }),
        )
    };
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct V {
    pub __vptr: VPtr<V_VTable>,
    pub b: i32,
}
pub struct V_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut V, ::std::any::TypeId) -> *mut (),
    pub f: unsafe fn(LvalueRef<V>, ParameterObject<I>, LvalueRef<Const<i32>>) -> i32,
}
impl V {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<V>(c"1V"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<V>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        f: |__this, __a0, __a1| unsafe {
            V::f(LvalueRef::bind((__this.as_ptr() as *mut V)), __a0, __a1)
        },
    };
    pub unsafe fn f_virtual(
        this: LvalueRef<V>,
        __a0: ParameterObject<I>,
        __a1: LvalueRef<Const<i32>>,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut V)).__vptr.get().f;
        __f(this, __a0, __a1)
    }
}
impl Polymorphic for V {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut V) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut V);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl V {
    pub unsafe fn f(this: LvalueRef<Self>, i: ParameterObject<I>, k: LvalueRef<Const<i32>>) -> i32 {
        let i = (i.as_ptr() as *mut I);
        let this = (this.as_ptr() as *mut V);
        let k = (k.as_ptr() as *const i32);
        return ((((*this).b) + ((*i).v)) + (*k));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&V::__VTABLE_0));
        (&raw mut (*this).b).write(0_i32);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<V>>) {
        let _a0 = (_a0.as_ptr() as *const V);
        (&raw mut (*this).__vptr).write(VPtr::new(&V::__VTABLE_0));
        (&raw mut (*this).b).write((*_a0).b);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<V>) {
        let _a0 = (_a0.as_ptr() as *mut V);
        (&raw mut (*this).__vptr).write(VPtr::new(&V::__VTABLE_0));
        (&raw mut (*this).b).write((*_a0).b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W {
    pub __base: V,
}
impl W {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<W>(c"1W"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, W, __base) as *mut W);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<W>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<V>() {
                return (base_ptr!(__p, __base) as *mut V).cast();
            }
            ::core::ptr::null_mut()
        },
        f: |__this, __a0, __a1| unsafe {
            W::f(
                LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut V), W, __base) as *mut W)),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn f_virtual(
        this: LvalueRef<W>,
        __a0: ParameterObject<I>,
        __a1: LvalueRef<Const<i32>>,
    ) -> i32 {
        V::f_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut W), __base) as *mut V)),
            __a0,
            __a1,
        )
    }
}
impl Upcast<V> for W {
    unsafe fn upcast(__p: *mut W) -> *mut V {
        (base_ptr!(__p, __base) as *mut V)
    }
}
impl Downcast<W> for V {
    unsafe fn downcast(__p: *mut V) -> *mut W {
        (derived_ptr!(__p, W, __base) as *mut W)
    }
}
impl Polymorphic for W {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut W) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut V);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl W {
    pub unsafe fn f(this: LvalueRef<Self>, i: ParameterObject<I>, k: LvalueRef<Const<i32>>) -> i32 {
        let i = (i.as_ptr() as *mut I);
        let this = (this.as_ptr() as *mut W);
        let k = (k.as_ptr() as *const i32);
        return (((*i).v) * (*k));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        V::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&W::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W>>) {
        let _a0 = (_a0.as_ptr() as *const W);
        V::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&W::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W>) {
        let _a0 = (_a0.as_ptr() as *mut W);
        V::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&W::__VTABLE_0));
    }
}
pub unsafe fn rv_4(mut v: *mut V) -> *mut V {
    libc::printf(c"r ".as_ptr() as *const libc::c_char);
    return v;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct O {
    pub n: i32,
}
impl O {
    pub unsafe fn operator_shl(this: LvalueRef<Self>, i: ParameterObject<I>) -> LvalueRef<O> {
        let i = (i.as_ptr() as *mut I);
        let this = (this.as_ptr() as *mut O);
        (*this).n += (*i).v;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_index(this: LvalueRef<Self>, i: ParameterObject<I>) -> i32 {
        let i = (i.as_ptr() as *mut I);
        let this = (this.as_ptr() as *mut O);
        return (((*this).n) + ((*i).v));
    }
    pub unsafe fn operator_call(
        this: LvalueRef<Self>,
        i: ParameterObject<I>,
        j: LvalueRef<Const<i32>>,
    ) -> i32 {
        let i = (i.as_ptr() as *mut I);
        let this = (this.as_ptr() as *mut O);
        let j = (j.as_ptr() as *const i32);
        return ((((*this).n) + ((*i).v)) + (*j));
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        i: ParameterObject<I>,
    ) -> LvalueRef<O> {
        let i = (i.as_ptr() as *mut I);
        let this = (this.as_ptr() as *mut O);
        (*this).n += (*i).v;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for O {
    fn default() -> Self {
        unsafe { O { n: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct F {
    pub n: i32,
}
impl F {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for F {
    fn default() -> Self {
        unsafe { F { n: 0 } }
    }
}
pub unsafe fn operator_shl_5(f: LvalueRef<F>, x: LvalueRef<Const<i32>>) -> LvalueRef<F> {
    let f = (f.as_ptr() as *mut F);
    let x = (x.as_ptr() as *const i32);
    (*f).n += (*x);
    return LvalueRef::bind(f);
}
pub unsafe fn operator_shr_6(f: LvalueRef<F>, x: ParameterObject<I>) -> LvalueRef<F> {
    let x = (x.as_ptr() as *mut I);
    let f = (f.as_ptr() as *mut F);
    (*f).n += (*x).v;
    return LvalueRef::bind(f);
}
pub unsafe fn ro_7(o: LvalueRef<O>) -> LvalueRef<O> {
    let o = (o.as_ptr() as *mut O);
    libc::printf(c"r ".as_ptr() as *const libc::c_char);
    return LvalueRef::bind(o);
}
pub unsafe fn rf_8(o: LvalueRef<F>) -> LvalueRef<F> {
    let o = (o.as_ptr() as *mut F);
    libc::printf(c"r ".as_ptr() as *const libc::c_char);
    return LvalueRef::bind(o);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Run {
    __empty: u8,
}
impl Run {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__empty).write(0);
        object!(w, W::constructor_1());
        w.__base.b = 5;
        {
            temporary!(__tmp_10: I = ZeroInitialization::zero_init());
            temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
            libc::printf(
                c"%d\n".as_ptr() as *const libc::c_char,
                ({
                    let __object = &raw mut (*rv_4((&mut w.__base as *mut V)));
                    temporary!(__tmp_10, I::constructor_1(&raw mut __tmp_10, a_3(3,)));
                    temporary!(__tmp_11 = a_3(4,));
                    V::f_virtual(
                        LvalueRef::bind(__object),
                        ParameterObject::bind(&mut __tmp_10),
                        LvalueRef::bind(&mut __tmp_11),
                    )
                }),
            )
        };
        let mut o: O = <O>::default();
        {
            temporary!(__tmp_12: I = ZeroInitialization::zero_init());
            temporary!(__tmp_13: I = ZeroInitialization::zero_init());
            ({
                let __object = &raw mut (*(({
                    let __object = &raw mut (*((ro_7(LvalueRef::bind(&mut o))).as_ptr() as *mut O));
                    temporary!(__tmp_12, I::constructor_1(&raw mut __tmp_12, a_3(1,)));
                    O::operator_shl(
                        LvalueRef::bind(__object),
                        ParameterObject::bind(&mut __tmp_12),
                    )
                })
                .as_ptr() as *mut O));
                temporary!(__tmp_13, I::constructor_1(&raw mut __tmp_13, a_3(2,)));
                O::operator_shl(
                    LvalueRef::bind(__object),
                    ParameterObject::bind(&mut __tmp_13),
                )
            })
        };
        {
            temporary!(__tmp_14: I = ZeroInitialization::zero_init());
            libc::printf(
                c"%d\n".as_ptr() as *const libc::c_char,
                ({
                    let __object = &raw mut (*((ro_7(LvalueRef::bind(&mut o))).as_ptr() as *mut O));
                    temporary!(__tmp_14, I::constructor_1(&raw mut __tmp_14, a_3(3,)));
                    O::operator_index(
                        LvalueRef::bind(__object),
                        ParameterObject::bind(&mut __tmp_14),
                    )
                }),
            )
        };
        {
            temporary!(__tmp_15: I = ZeroInitialization::zero_init());
            temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
            libc::printf(
                c"%d\n".as_ptr() as *const libc::c_char,
                ({
                    let __object = &raw mut (*((ro_7(LvalueRef::bind(&mut o))).as_ptr() as *mut O));
                    temporary!(__tmp_15, I::constructor_1(&raw mut __tmp_15, a_3(4,)));
                    temporary!(__tmp_16 = a_3(5,));
                    O::operator_call(
                        LvalueRef::bind(__object),
                        ParameterObject::bind(&mut __tmp_15),
                        LvalueRef::bind(&mut __tmp_16),
                    )
                }),
            )
        };
        {
            temporary!(__tmp_17: I = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_17, I::constructor_1(&raw mut __tmp_17, a_3(6,)));
                O::operator_add_assign(
                    LvalueRef::bind(
                        &raw mut (*((ro_7(LvalueRef::bind(&mut o))).as_ptr() as *mut O)),
                    ),
                    ParameterObject::bind(&mut __tmp_17),
                )
            })
        };
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (o.n));
        let mut f: F = <F>::default();
        {
            temporary!(__tmp_18: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_19: i32 = ZeroInitialization::zero_init());
            ({
                let _f: *mut F = &mut (*(({
                    let _f: *mut F = ((rf_8(LvalueRef::bind(&mut f))).as_ptr() as *mut F);
                    temporary!(__tmp_18 = a_3(1,));
                    operator_shl_5(LvalueRef::bind(_f), LvalueRef::bind(&mut __tmp_18))
                })
                .as_ptr() as *mut F));
                temporary!(__tmp_19 = a_3(2,));
                operator_shl_5(LvalueRef::bind(_f), LvalueRef::bind(&mut __tmp_19))
            })
        };
        {
            temporary!(__tmp_20: I = ZeroInitialization::zero_init());
            temporary!(__tmp_21: I = ZeroInitialization::zero_init());
            ({
                let _f: *mut F = &mut (*(({
                    let _f: *mut F = ((rf_8(LvalueRef::bind(&mut f))).as_ptr() as *mut F);
                    temporary!(__tmp_20, I::constructor_1(&raw mut __tmp_20, a_3(3,)));
                    operator_shr_6(LvalueRef::bind(_f), ParameterObject::bind(&mut __tmp_20))
                })
                .as_ptr() as *mut F));
                temporary!(__tmp_21, I::constructor_1(&raw mut __tmp_21, a_3(4,)));
                operator_shr_6(LvalueRef::bind(_f), ParameterObject::bind(&mut __tmp_21))
            })
        };
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (f.n));
    }
}
pub static mut run_9: std::cell::LazyCell<Run> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: Run = ZeroInitialization::zero_init();
        Run::constructor_1(&raw mut __v);
        __v
    }
});
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const run_9);
}
