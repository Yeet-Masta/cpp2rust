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
pub struct Wrap_1_ {
    __empty: EmptyObject,
}
impl Wrap_1_ {
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const Wrap_1_;
        return *(((this as *mut ::libc::c_void) as *mut *mut i32).offset(-((1) as isize)));
    }
    pub unsafe fn none(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const Wrap_1_;
        return !(!(Wrap_1_::data(LvalueRef::bind(this))).is_null());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Wrap_2_ {
    __empty: EmptyObject,
}
impl Wrap_2_ {
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const Wrap_2_;
        return *(((this as *mut ::libc::c_void) as *mut *mut i32).offset(-((2) as isize)));
    }
    pub unsafe fn none(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const Wrap_2_;
        return !(!(Wrap_2_::data(LvalueRef::bind(this))).is_null());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Wrap_3_ {
    __empty: EmptyObject,
}
impl Wrap_3_ {
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const Wrap_3_;
        return *(((this as *mut ::libc::c_void) as *mut *mut i32).offset(-((3) as isize)));
    }
    pub unsafe fn none(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const Wrap_3_;
        return !(!(Wrap_3_::data(LvalueRef::bind(this))).is_null());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Lazy_1_ {
    pub __base: EmptyBase<Wrap_1_>,
    pub p: *mut i32,
}
impl Lazy_1_ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const Lazy_1_;
        if !(!((*this).p).is_null()) {
            (*(&raw const (*this).p).cast_mut()) = if Wrap_1_::none(LvalueRef::bind(
                &raw const (*(&raw const (*this).__base).cast_mut().cast::<Wrap_1_>()),
            )) {
                std::ptr::null_mut()
            } else {
                Wrap_1_::data(LvalueRef::bind(
                    &raw const (*(&raw const (*this).__base).cast_mut().cast::<Wrap_1_>()),
                ))
            };
        }
        return (*this).p;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Lazy_2_ {
    pub __base: EmptyBase<Wrap_2_>,
    pub p: *mut i32,
}
impl Lazy_2_ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const Lazy_2_;
        if !(!((*this).p).is_null()) {
            (*(&raw const (*this).p).cast_mut()) = if Wrap_2_::none(LvalueRef::bind(
                &raw const (*(&raw const (*this).__base).cast_mut().cast::<Wrap_2_>()),
            )) {
                std::ptr::null_mut()
            } else {
                Wrap_2_::data(LvalueRef::bind(
                    &raw const (*(&raw const (*this).__base).cast_mut().cast::<Wrap_2_>()),
                ))
            };
        }
        return (*this).p;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Lazy_3_ {
    pub __base: EmptyBase<Wrap_3_>,
    pub p: *mut i32,
}
impl Lazy_3_ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const Lazy_3_;
        if !(!((*this).p).is_null()) {
            (*(&raw const (*this).p).cast_mut()) = if Wrap_3_::none(LvalueRef::bind(
                &raw const (*(&raw const (*this).__base).cast_mut().cast::<Wrap_3_>()),
            )) {
                std::ptr::null_mut()
            } else {
                Wrap_3_::data(LvalueRef::bind(
                    &raw const (*(&raw const (*this).__base).cast_mut().cast::<Wrap_3_>()),
                ))
            };
        }
        return (*this).p;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Face {
    pub d: *mut i32,
    pub a: Lazy_1_,
    pub b: Lazy_2_,
    pub c: Lazy_3_,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct E1 {
    __empty: EmptyObject,
}
impl E1 {
    pub unsafe fn one(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const E1;
        return 1;
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<E1>>) -> bool {
        let this = this.as_ptr() as *const E1;
        let _a0 = _a0.as_ptr() as *const E1;
        return true;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
pub struct E2 {
    __empty: EmptyObject,
}
impl E2 {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<E2>>) {
        let _a0 = _a0.as_ptr() as *const E2;
        libc::puts(c"copy E2".as_ptr());
    }
    pub unsafe fn two(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const E2;
        return 2;
    }
}
impl CopyAssignable for E2 {
    unsafe fn copy_assign(this: LvalueRef<Self>, _a0: LvalueRef<Const<E2>>) -> LvalueRef<E2> {
        let this = this.as_ptr() as *mut E2;
        let _a0 = _a0.as_ptr() as *const E2;
        libc::puts(c"assign E2".as_ptr());
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for E2 {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut E2;
        libc::puts(c"~E2".as_ptr());
    }
}
impl Default for E2 {
    fn default() -> Self {
        unsafe {
            E2 {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(
    TypeTraits,
    Copy,
    Clone,
    CppRecord,
    TriviallyDefaultConstructible,
    Destructible,
    TriviallyDestructible,
)]
pub struct NoCopy {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct A {
    pub a: i32,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut v: i32) {
        (&raw mut (*this).a).write(v);
    }
}
impl Default for A {
    fn default() -> Self {
        unsafe { A { a: 7 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct D {
    pub __base_1: EmptyBase<E1>,
    pub __base: A,
    pub d: i32,
}
impl D {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for D {
    fn default() -> Self {
        unsafe {
            D {
                __base: <A>::default(),
                __base_1: EmptyBase::new(<E1>::default()),
                d: 8,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, MoveAssignable)]
pub struct F {
    pub __base: EmptyBase<E1>,
    pub __base_1: EmptyBase<E2>,
    pub f: i32,
}
impl F {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut v: i32) {
        _ = <E2>::default();
        (&raw mut (*this).f).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<F>>) {
        let o = o.as_ptr() as *const F;
        E2::constructor_2(
            (&raw const (*this).__base_1).cast_mut().cast::<E2>(),
            LvalueRef::bind(&(*(&raw const (*o).__base_1).cast_mut().cast::<E2>())),
        );
        (&raw mut (*this).f).write((*o).f);
    }
}
impl CopyAssignable for F {
    unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<F>>) -> LvalueRef<F> {
        let this = this.as_ptr() as *mut F;
        let o = o.as_ptr() as *const F;
        _ = (
            &raw const (*(&mut (*(&raw const (*this).__base).cast_mut().cast::<E1>()) as *mut E1)),
            *(&raw const (*o).__base).cast_mut().cast::<E1>(),
        );
        assign!(
            (*(&mut (*(&raw const (*this).__base_1).cast_mut().cast::<E2>()) as *mut E2)) =
                *(&raw const (*o).__base_1).cast_mut().cast::<E2>()
        );
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for F {
    fn default() -> Self {
        unsafe {
            F {
                __base: EmptyBase::new(<E1>::default()),
                __base_1: EmptyBase::new(<E2>::default()),
                f: 9,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct G {
    pub __base_1: EmptyBase<NoCopy>,
    pub __base: D,
    pub g: libc::c_char,
}
impl G {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for G {
    fn default() -> Self {
        unsafe {
            G {
                __base: <D>::default(),
                __base_1: EmptyBase::new(<NoCopy>::default()),
                g: (1 as libc::c_char),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct H {
    pub __base: E1,
    pub m: E1,
    pub h: libc::c_char,
}
impl H {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for H {
    fn default() -> Self {
        unsafe {
            H {
                __base: <E1>::default(),
                m: <E1>::default(),
                h: (2 as libc::c_char),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct I {
    pub __base: EmptyBase<E1>,
    pub __base_1: EmptyBase<E2>,
    __empty: EmptyObject,
}
impl I {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<I>>) {
        let _a0 = _a0.as_ptr() as *const I;
        E2::constructor_2(
            (&raw const (*this).__base_1).cast_mut().cast::<E2>(),
            LvalueRef::bind(&(*(&raw const (*_a0).__base_1).cast_mut().cast::<E2>())),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<I>) {
        let _a0 = _a0.as_ptr() as *mut I;
        E2::constructor_2(
            (&raw const (*this).__base_1).cast_mut().cast::<E2>(),
            LvalueRef::bind(&mut (*(&raw const *&(*_a0).__base_1).cast_mut().cast::<E2>())),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for I {
    fn default() -> Self {
        unsafe {
            I {
                __empty: EmptyObject::new(),
                __base: EmptyBase::new(<E1>::default()),
                __base_1: EmptyBase::new(<E2>::default()),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct J {
    pub __base: EmptyBase<I>,
    pub j: i16,
}
impl J {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<J>>) {
        let _a0 = _a0.as_ptr() as *const J;
        I::constructor_2(
            (&raw const (*this).__base).cast_mut().cast::<I>(),
            LvalueRef::bind(&(*(&raw const (*_a0).__base).cast_mut().cast::<I>())),
        );
        (&raw mut (*this).j).write((*_a0).j);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<J>) {
        let _a0 = _a0.as_ptr() as *mut J;
        I::constructor_3(
            (&raw const (*this).__base).cast_mut().cast::<I>(),
            RvalueRef::bind(&mut (*(&raw const *&(*_a0).__base).cast_mut().cast::<I>())),
        );
        (&raw mut (*this).j).write((*_a0).j);
    }
}
impl Default for J {
    fn default() -> Self {
        unsafe {
            J {
                __base: EmptyBase::new(<I>::default()),
                j: 5_i16,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Crtp_K_ {
    __empty: EmptyObject,
}
impl Crtp_K_ {
    pub unsafe fn self_1(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<K>> {
        let this = this.as_ptr() as *const Crtp_K_;
        return LvalueRef::bind(&(*(derived_ptr!(this, K, __base) as *const K)));
    }
    pub unsafe fn self_2(this: LvalueRef<Self>) -> LvalueRef<K> {
        let this = this.as_ptr() as *mut Crtp_K_;
        return LvalueRef::bind(&mut (*(derived_ptr!(this, K, __base) as *mut K)));
    }
    pub unsafe fn twice(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Crtp_K_;
        return (2)
            * (K::value(LvalueRef::bind(
                &raw const (*((Crtp_K_::self_1(LvalueRef::bind(this))).as_ptr() as *const K)),
            )));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct K {
    pub __base: EmptyBase<Crtp_K_>,
    pub v: i64,
}
impl K {
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const K;
        return (*this).v as i32;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for K {
    fn default() -> Self {
        unsafe {
            K {
                __base: EmptyBase::new(<Crtp_K_>::default()),
                v: 21_i64,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Del {
    __empty: EmptyObject,
}
impl Del {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const Del;
        c_free(p as *mut ::libc::c_void);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Uniq_int__Del_ {
    pub __base: EmptyBase<Del>,
    pub p: *mut i32,
}
impl Uniq_int__Del_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).p).write(p);
    }
    pub unsafe fn set(this: LvalueRef<Self>, mut v: i32) {
        let this = this.as_ptr() as *mut Uniq_int__Del_;
        (*(*this).p) = v;
    }
    pub unsafe fn del(this: LvalueRef<Self>) -> LvalueRef<Del> {
        let this = this.as_ptr() as *mut Uniq_int__Del_;
        return LvalueRef::bind(&mut (*(&raw const (*this).__base).cast_mut().cast::<Del>()));
    }
}
impl Destructible for Uniq_int__Del_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Uniq_int__Del_;
        {
            let _p: *mut i32 = (*this).p;
            Del::operator_call(
                LvalueRef::bind(&raw const (*(&raw const (*this).__base).cast_mut().cast::<Del>())),
                _p,
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Vir {
    pub __base: EmptyBase<E1>,
    pub __vptr: VPtr<Vir_VTable>,
    pub k: i32,
}
pub struct Vir_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Vir, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Vir),
    pub __destroy: unsafe fn(*mut Vir),
    pub f: unsafe fn(LvalueRef<Vir>) -> i32,
}
impl Vir {
    const __VTABLE_0: Vir_VTable = Vir_VTable {
        __type: TypeInfo::of::<Vir>(c"3Vir"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Vir>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<E1>() {
                return (base_ptr!(__p, __base) as *mut E1).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| unsafe { Vir::f(LvalueRef::bind(__this.as_ptr() as *mut Vir)) },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Vir>) -> i32 {
        let __f = (*(this.as_ptr() as *mut Vir)).__vptr.get().f;
        __f(this)
    }
}
impl Vir {
    unsafe fn delete_virtual(__p: *mut Vir) {
        let __p = __p as *mut Vir;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Vir {
    unsafe fn destroy_virtual(this: LvalueRef<Vir>) {
        let __p = this.as_ptr() as *mut Vir;
        let __p = __p as *mut Vir;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Vir {
    pub unsafe fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Vir;
        return ((*this).k)
            + (E1::one(LvalueRef::bind(
                &raw const (*(&raw const (*this).__base).cast_mut().cast::<E1>()),
            )));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Vir>>) {
        let _a0 = _a0.as_ptr() as *const Vir;
        (&raw mut (*this).__vptr).write(VPtr::new(&Vir::__VTABLE_0));
        (&raw mut (*this).k).write((*_a0).k);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Vir::__VTABLE_0));
        (&raw mut (*this).k).write(3);
    }
}
impl Destructible for Vir {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Vir;
        (&raw mut (*this).__vptr).write(VPtr::new(&Vir::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Vir2 {
    pub __base: EmptyBase<E2>,
    pub __base_1: Vir,
}
impl Vir2 {
    const __VTABLE_0: Vir_VTable = Vir_VTable {
        __type: TypeInfo::of::<Vir2>(c"4Vir2"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Vir2, __base_1) as *mut Vir2;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Vir2>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<E2>() {
                return (base_ptr!(__p, __base) as *mut E2).cast();
            }
            if __type == ::std::any::TypeId::of::<Vir>() {
                return (base_ptr!(__p, __base_1) as *mut Vir).cast();
            }
            if __type == ::std::any::TypeId::of::<E1>() {
                return (base_ptr!(__p, __base_1.__base) as *mut E1).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Vir2, __base_1) as *mut Vir2;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Vir2, __base_1) as *mut Vir2;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| unsafe {
            Vir2::f(LvalueRef::bind(
                derived_ptr!(__this.as_ptr() as *mut Vir, Vir2, __base_1) as *mut Vir2,
            ))
        },
    };
    pub unsafe fn f_virtual(this: LvalueRef<Vir2>) -> i32 {
        Vir::f_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *mut Vir2, __base_1) as *mut Vir,
        ))
    }
}
impl Vir2 {
    unsafe fn delete_virtual(__p: *mut Vir2) {
        let __p = base_ptr!(__p, __base_1) as *mut Vir;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Vir2 {
    unsafe fn destroy_virtual(this: LvalueRef<Vir2>) {
        let __p = this.as_ptr() as *mut Vir2;
        let __p = base_ptr!(__p, __base_1) as *mut Vir;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Vir2 {
    pub unsafe fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Vir2;
        return (E2::two(LvalueRef::bind(
            &raw const (*(&raw const (*this).__base).cast_mut().cast::<E2>()),
        ))) * ((*this).__base_1.k);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Vir2>>) {
        let _a0 = _a0.as_ptr() as *const Vir2;
        E2::constructor_2(
            (&raw const (*this).__base).cast_mut().cast::<E2>(),
            LvalueRef::bind(&(*(&raw const (*_a0).__base).cast_mut().cast::<E2>())),
        );
        Vir::constructor_2(&raw mut (*this).__base_1, LvalueRef::bind(&(*_a0).__base_1));
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&Vir2::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Vir2>) {
        let _a0 = _a0.as_ptr() as *mut Vir2;
        E2::constructor_2(
            (&raw const (*this).__base).cast_mut().cast::<E2>(),
            LvalueRef::bind(&mut (*(&raw const *&(*_a0).__base).cast_mut().cast::<E2>())),
        );
        Vir::constructor_2(
            &raw mut (*this).__base_1,
            LvalueRef::bind(&mut (*_a0).__base_1),
        );
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&Vir2::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <E2>::default();
        Vir::constructor_1(&raw mut (*this).__base_1);
        (&raw mut (*this).__base_1.__vptr).write(VPtr::new(&Vir2::__VTABLE_0));
    }
}
pub unsafe fn as_e1_0(d: LvalueRef<Const<D>>) -> LvalueRef<Const<E1>> {
    let d = d.as_ptr() as *const D;
    return LvalueRef::bind(&(*(&raw const (*d).__base_1).cast_mut().cast::<E1>()));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 5;
    let mut f: Face = Face {
        d: (&mut x as *mut i32),
        a: <Lazy_1_>::default(),
        b: <Lazy_2_>::default(),
        c: <Lazy_3_>::default(),
    };
    f.a.p = std::ptr::null_mut();
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        ((Lazy_1_::get(LvalueRef::bind(&raw const f.a))) == (&mut x as *mut i32)) as i32,
        *Lazy_1_::get(LvalueRef::bind(&raw const f.a)),
        ::std::mem::size_of::<Face>() as i32,
    );
    f.b.p = std::ptr::null_mut();
    f.a.p = &mut x as *mut i32;
    f.c.p = f.b.p;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((Lazy_3_::get(LvalueRef::bind(&raw const f.c))) == (&mut x as *mut i32)) as i32,
        ((Lazy_2_::get(LvalueRef::bind(&raw const f.b))) == (&mut x as *mut i32)) as i32,
    );
    libc::printf(
        c"%zu %zu %zu %zu %zu %zu %zu\n".as_ptr() as *const libc::c_char,
        ::std::mem::size_of::<D>(),
        ::std::mem::size_of::<F>(),
        ::std::mem::size_of::<G>(),
        ::std::mem::size_of::<H>(),
        ::std::mem::size_of::<I>(),
        ::std::mem::size_of::<J>(),
        ::std::mem::size_of::<K>(),
    );
    libc::printf(
        c"%zu %zu %zu %zu\n".as_ptr() as *const libc::c_char,
        ::std::mem::size_of::<E1>(),
        ::std::mem::size_of::<[E1; 3]>(),
        ::std::mem::size_of::<Uniq_int__Del_>(),
        ::std::mem::align_of::<J>(),
    );
    let mut d: D = <D>::default();
    let mut d2: D = d;
    d2.__base.a = 4;
    d2.d = 3;
    E1::operator_eq(
        LvalueRef::bind(&raw const (*((as_e1_0(LvalueRef::bind(&d2))).as_ptr() as *const E1))),
        LvalueRef::bind(&(*(&raw const d.__base_1).cast_mut().cast::<E1>())),
    );
    _ = (
        &raw const (*(&raw const d.__base_1).cast_mut().cast::<E1>()),
        *(&raw const d2.__base_1).cast_mut().cast::<E1>(),
    );
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        d.__base.a,
        d.d,
        E1::one(LvalueRef::bind(
            &raw const (*(&raw const d.__base_1).cast_mut().cast::<E1>()),
        )),
    );
    d = d2;
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, d.__base.a, d.d);
    let mut ep: *const E1 = &(*(&raw const d2.__base_1).cast_mut().cast::<E1>()) as *const E1;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(derived_ptr!(ep, D, __base_1) as *const D)).d,
    );
    swap((&mut d).bind_lvalue(), (&mut d2).bind_lvalue());
    {
        object!(g, F::constructor_2(3));
        object!(h, F::constructor_2(4));
        assign!(g = h);
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, g.f);
        object!(i, F::constructor_3(LvalueRef::bind(&h)));
        _ = (
            &raw const (*(&raw const i.__base).cast_mut().cast::<E1>()),
            <E1>::default(),
        );
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            i.f,
            E2::two(LvalueRef::bind(
                &raw const (*(&raw const i.__base_1).cast_mut().cast::<E2>()),
            )),
        );
        let mut arr: [F; 2] = ZeroInitialization::zero_init();
        {
            F::constructor_2(&raw mut (*&raw mut arr)[0], 1);
            F::constructor_2(&raw mut (*&raw mut arr)[1], 2);
        };
        let _dtor_arr = DestroyGuard::new(&raw mut arr);
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, arr[(1) as usize].f);
    }
    let mut g: G = <G>::default();
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        g.__base.__base.a,
        g.__base.d,
        g.g as i32,
    );
    let mut h: H = <H>::default();
    let mut h2: H = h;
    _ = (&raw const h2.m, h.m);
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, h2.h as i32);
    let mut j: J = <J>::default();
    let _dtor_j = DestroyGuard::new(&raw mut j);
    object!(k, J::constructor_3(LvalueRef::bind(&j)));
    assign!(k = j);
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        k.j as i32,
        E2::two(LvalueRef::bind(
            &raw const (*(&raw const (*(&raw const k.__base).cast_mut().cast::<I>()).__base_1)
                .cast_mut()
                .cast::<E2>()),
        )),
    );
    let mut q: K = <K>::default();
    libc::printf(
        c"%d %ld\n".as_ptr() as *const libc::c_char,
        Crtp_K_::twice(LvalueRef::bind(
            &raw const (*(&raw const q.__base).cast_mut().cast::<Crtp_K_>()),
        )),
        (*((Crtp_K_::self_2(LvalueRef::bind(
            &raw mut (*(&raw const q.__base).cast_mut().cast::<Crtp_K_>()),
        )))
        .as_ptr() as *mut K))
            .v,
    );
    {
        object!(
            u,
            Uniq_int__Del_::constructor_1((c_malloc(4_usize)) as *mut i32)
        );
        Uniq_int__Del_::set(LvalueRef::bind(&raw mut u), 6);
        _ = (
            &raw const (*((Uniq_int__Del_::del(LvalueRef::bind(&raw mut u))).as_ptr() as *mut Del)),
            <Del>::default(),
        );
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, *u.p);
    }
    let mut v: *mut Vir = base_ptr!(
        {
            let __p: *mut Vir2 = Box::leak(Box::new(<Vir2>::zero_init()));
            Vir2::constructor_1(__p);
            __p
        },
        __base_1
    ) as *mut Vir;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        Vir::f_virtual(LvalueRef::bind(&raw mut (*v))),
    );
    {
        let __p = v;
        if !__p.is_null() {
            let __p = __p as *mut Vir;
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    let mut e: E1 = <E1>::default();
    let mut e2: E1 = e;
    _ = (&raw const e, e2);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        E1::one(LvalueRef::bind(&raw const e)),
    );
    0
}
impl Constructor<(RvalueRef<Self>,)> for D {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
