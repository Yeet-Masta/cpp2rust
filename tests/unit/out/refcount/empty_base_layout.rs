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
pub struct Wrap_1_ {}
impl Wrap_1_ {
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return (((this).to_any().reinterpret_cast::<Ptr<i32>>()).offset(-((1) as isize))).read();
    }
    pub fn none(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !(!({ Wrap_1_::data(LvalueRef::bind(this.clone())) }).is_null());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Wrap_2_ {}
impl Wrap_2_ {
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return (((this).to_any().reinterpret_cast::<Ptr<i32>>()).offset(-((2) as isize))).read();
    }
    pub fn none(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !(!({ Wrap_2_::data(LvalueRef::bind(this.clone())) }).is_null());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Wrap_3_ {}
impl Wrap_3_ {
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return (((this).to_any().reinterpret_cast::<Ptr<i32>>()).offset(-((3) as isize))).read();
    }
    pub fn none(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !(!({ Wrap_3_::data(LvalueRef::bind(this.clone())) }).is_null());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Lazy_1_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Wrap_1_,
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl Lazy_1_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        if !(!(field!(this, p).cloned()).is_null()) {
            let __rhs = if { Wrap_1_::none(LvalueRef::bind(field_ptr!(this, __base))) } {
                Ptr::<i32>::null()
            } else {
                { Wrap_1_::data(LvalueRef::bind(field_ptr!(this, __base))) }
            };
            field!(this, p).write(__rhs);
        }
        return field!(this, p).cloned();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Lazy_2_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Wrap_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl Lazy_2_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        if !(!(field!(this, p).cloned()).is_null()) {
            let __rhs = if { Wrap_2_::none(LvalueRef::bind(field_ptr!(this, __base))) } {
                Ptr::<i32>::null()
            } else {
                { Wrap_2_::data(LvalueRef::bind(field_ptr!(this, __base))) }
            };
            field!(this, p).write(__rhs);
        }
        return field!(this, p).cloned();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Lazy_3_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Wrap_3_,
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl Lazy_3_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        if !(!(field!(this, p).cloned()).is_null()) {
            let __rhs = if { Wrap_3_::none(LvalueRef::bind(field_ptr!(this, __base))) } {
                Ptr::<i32>::null()
            } else {
                { Wrap_3_::data(LvalueRef::bind(field_ptr!(this, __base))) }
            };
            field!(this, p).write(__rhs);
        }
        return field!(this, p).cloned();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct Face {
    #[offset(0)]
    #[byte_size(8)]
    pub d: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub a: Lazy_1_,
    #[offset(16)]
    #[byte_size(8)]
    pub b: Lazy_2_,
    #[offset(24)]
    #[byte_size(8)]
    pub c: Lazy_3_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct E1 {}
impl E1 {
    pub fn one(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 1;
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<E1>>) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return true;
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(1)]
pub struct E2 {}
impl E2 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<E2>>) {
        let _a0 = _a0.const_cast();
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"copy E2")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    pub fn two(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 2;
    }
}
impl CopyAssignable for E2 {
    fn copy_assign(this: LvalueRef<Self>, _a0: LvalueRef<Const<E2>>) -> LvalueRef<E2> {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"assign E2")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for E2 {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"~E2")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
}
impl Default for E2 {
    fn default() -> Self {
        { E2 {} }
    }
}
#[derive(
    TypeTraits, CppRecord, TriviallyDefaultConstructible, Destructible, TriviallyDestructible,
)]
#[byte_size(1)]
pub struct NoCopy {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub a: i32,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut v: i32) {
        field!(this, a).write(v);
    }
}
impl Default for A {
    fn default() -> Self {
        { A { a: 7 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct D {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: A,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_1: E1,
    #[offset(4)]
    pub d: i32,
}
impl D {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for D {
    fn default() -> Self {
        {
            D {
                __base: <A>::default(),
                __base_1: <E1>::default(),
                d: 8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, MoveAssignable)]
#[byte_size(4)]
pub struct F {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: E1,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_1: E2,
    #[offset(0)]
    pub f: i32,
}
impl F {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut v: i32) {
        field!(this, __base).write(<E1>::default());
        field!(this, __base_1).write(<E2>::default());
        field!(this, f).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<F>>) {
        let o = o.const_cast();
        field!(this, __base).write(field!(o, __base).read());
        E2::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(o, __base_1)),
        );
        field!(this, f).write(field!(o, f).read());
    }
}
impl CopyAssignable for F {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<F>>) -> LvalueRef<F> {
        let this = this.as_pointer();
        let o = o.const_cast();
        (field_ptr!(this, __base)).write(field!(o, __base).read());
        assign!(*(field_ptr!(this, __base_1)) = *field_ptr!(o, __base_1));
        return LvalueRef::bind((this).clone());
    }
}
impl Default for F {
    fn default() -> Self {
        {
            F {
                __base: <E1>::default(),
                __base_1: <E2>::default(),
                f: 9,
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(12)]
pub struct G {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: D,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_1: NoCopy,
    #[offset(8)]
    pub g: i8,
}
impl G {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for G {
    fn default() -> Self {
        {
            G {
                __base: <D>::default(),
                __base_1: <NoCopy>::default(),
                g: 1_i8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(3)]
pub struct H {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: E1,
    #[offset(1)]
    #[byte_size(1)]
    pub m: E1,
    #[offset(2)]
    pub h: i8,
}
impl H {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for H {
    fn default() -> Self {
        {
            H {
                __base: <E1>::default(),
                m: <E1>::default(),
                h: 2_i8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(1)]
pub struct I {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: E1,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_1: E2,
}
impl I {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<I>>) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(field!(_a0, __base).read());
        E2::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<I>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        E2::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for I {
    fn default() -> Self {
        {
            I {
                __base: <E1>::default(),
                __base_1: <E2>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(2)]
pub struct J {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: I,
    #[offset(0)]
    pub j: i16,
}
impl J {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<J>>) {
        let _a0 = _a0.const_cast();
        I::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, j).write(field!(_a0, j).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<J>) {
        let _a0 = _a0.as_pointer();
        I::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, j).write({ (*_a0.upgrade().deref()).j });
    }
}
impl Default for J {
    fn default() -> Self {
        {
            J {
                __base: <I>::default(),
                j: 5_i16,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Crtp_K_ {}
impl Crtp_K_ {
    pub fn self_1(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<K>> {
        let this = this.const_cast();
        return LvalueRef::bind(((this).clone()).derived_ptr::<K>(offset_of_field!(K, __base)));
    }
    pub fn self_2(this: LvalueRef<Self>) -> LvalueRef<K> {
        let this = this.as_pointer();
        return LvalueRef::bind(((this).clone()).derived_ptr::<K>(offset_of_field!(K, __base)));
    }
    pub fn twice(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 2
            * ({
                K::value(LvalueRef::bind(
                    ({ Crtp_K_::self_1(LvalueRef::bind(this.clone())) }).const_cast(),
                ))
            });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct K {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Crtp_K_,
    #[offset(0)]
    pub v: i64,
}
impl K {
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, v).read() as i32;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for K {
    fn default() -> Self {
        {
            K {
                __base: <Crtp_K_>::default(),
                v: 21_i64,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Del {}
impl Del {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        libcc2rs::c_free((p).to_any());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Uniq_int__Del_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Del,
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl Uniq_int__Del_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, __base).write(<Del>::default());
        field!(this, p).write((p).clone());
    }
    pub fn set(this: LvalueRef<Self>, mut v: i32) {
        let this = this.as_pointer();
        field!(this, p).cloned().write(v);
    }
    pub fn del(this: LvalueRef<Self>) -> LvalueRef<Del> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, __base));
    }
}
impl Destructible for Uniq_int__Del_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Del::operator_call(
            LvalueRef::bind(field_ptr!(this, __base)),
            field!(this, p).cloned(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Vir {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: E1,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Vir_VTable>,
    #[offset(8)]
    pub k: i32,
}
pub struct Vir_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Vir>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Vir>),
    pub __destroy: fn(Ptr<Vir>),
    pub f: fn(LvalueRef<Vir>) -> i32,
}
impl Vir {
    const __VTABLE_0: Vir_VTable = Vir_VTable {
        __type: TypeInfo::of::<Vir>(c"3Vir"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Vir>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<E1>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| Vir::f(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn f_virtual(this: LvalueRef<Vir>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().f;
        __f(this)
    }
}
impl Vir {
    fn delete_virtual(__p: Ptr<Vir>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Vir {
    fn destroy_virtual(this: LvalueRef<Vir>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Vir {
    pub fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return field!(this, k).read() + ({ E1::one(LvalueRef::bind(field_ptr!(this, __base))) });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Vir>>) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(field!(_a0, __base).read());
        field!(this, __vptr).write(VPtr::new(&Vir::__VTABLE_0));
        field!(this, k).write(field!(_a0, k).read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(<E1>::default());
        field!(this, __vptr).write(VPtr::new(&Vir::__VTABLE_0));
        field!(this, k).write(3);
    }
}
impl Destructible for Vir {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Vir::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Vir2 {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: E2,
    #[offset(0)]
    #[byte_size(16)]
    pub __base_1: Vir,
}
impl Vir2 {
    const __VTABLE_0: Vir_VTable = Vir_VTable {
        __type: TypeInfo::of::<Vir2>(c"4Vir2"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Vir2>(offset_of_field!(Vir2, __base_1));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Vir2>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<E2>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Vir>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<E1>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base_1), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Vir2>(offset_of_field!(Vir2, __base_1));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Vir2>(offset_of_field!(Vir2, __base_1));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| {
            Vir2::f(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<Vir2>(offset_of_field!(Vir2, __base_1)),
            ))
        },
    };
    pub fn f_virtual(this: LvalueRef<Vir2>) -> i32 {
        Vir::f_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base_1)),
        ))
    }
}
impl Vir2 {
    fn delete_virtual(__p: Ptr<Vir2>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base_1));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Vir2 {
    fn destroy_virtual(this: LvalueRef<Vir2>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base_1));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Vir2 {
    pub fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({ E2::two(LvalueRef::bind(field_ptr!(this, __base))) })
            * field!(field!(this, __base_1), k).read();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Vir2>>) {
        let _a0 = _a0.const_cast();
        E2::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        Vir::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&Vir2::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Vir2>) {
        let _a0 = _a0.as_pointer();
        E2::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        Vir::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&Vir2::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(<E2>::default());
        Vir::constructor_1(field_ptr!(this, __base_1));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&Vir2::__VTABLE_0));
    }
}
pub fn as_e1_0(d: LvalueRef<Const<D>>) -> LvalueRef<Const<E1>> {
    let d = d.const_cast();
    return LvalueRef::bind(field_ptr!(d, __base_1));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<i32> = Rc::new(RefCell::new(5));
    let f: Value<Face> = Rc::new(RefCell::new(Face {
        d: (x.as_pointer()),
        a: <Lazy_1_>::default(),
        b: <Lazy_2_>::default(),
        c: <Lazy_3_>::default(),
    }));
    (*f.borrow_mut()).a.p = Ptr::<i32>::null();
    printf!(
        b"%d %d %d\n",
        (({ Lazy_1_::get(LvalueRef::bind(field_ptr!(f.as_pointer(), a)),) }) == (x.as_pointer()))
            as i32,
        ({ Lazy_1_::get(LvalueRef::bind(field_ptr!(f.as_pointer(), a)),) }).read(),
        32usize as i32
    );
    (*f.borrow_mut()).b.p = Ptr::<i32>::null();
    (*f.borrow_mut()).a.p = x.as_pointer();
    (*f.borrow_mut()).c.p = { (*f.borrow()).b.p.clone() };
    printf!(
        b"%d %d\n",
        (({ Lazy_3_::get(LvalueRef::bind(field_ptr!(f.as_pointer(), c)),) }) == (x.as_pointer()))
            as i32,
        (({ Lazy_2_::get(LvalueRef::bind(field_ptr!(f.as_pointer(), b)),) }) == (x.as_pointer()))
            as i32
    );
    printf!(
        b"%zu %zu %zu %zu %zu %zu %zu\n",
        8usize,
        4usize,
        12usize,
        3usize,
        1usize,
        2usize,
        8usize
    );
    printf!(b"%zu %zu %zu %zu\n", 1usize, 3usize, 8usize, 2usize);
    let d: Value<D> = Rc::new(RefCell::new(<D>::default()));
    let d2: Value<D> = Rc::new(RefCell::new(*d.borrow()));
    (*d2.borrow_mut()).__base.a = 4;
    (*d2.borrow_mut()).d = 3;
    E1::operator_eq(
        LvalueRef::bind(({ as_e1_0(LvalueRef::bind(d2.as_pointer())) }).const_cast()),
        LvalueRef::bind(field_ptr!(d.as_pointer(), __base_1)),
    );
    (*d.borrow_mut()).__base_1 = { (*d2.borrow()).__base_1 };
    printf!(
        b"%d %d %d\n",
        { { (*d.borrow()).__base }.a },
        { (*d.borrow()).d },
        { E1::one(LvalueRef::bind(field_ptr!(d.as_pointer(), __base_1)),) }
    );
    (*d.borrow_mut()) = *d2.borrow();
    printf!(b"%d %d\n", { { (*d.borrow()).__base }.a }, {
        (*d.borrow()).d
    });
    let mut ep: Ptr<E1> = field_ptr!(d2.as_pointer(), __base_1);
    printf!(
        b"%d\n",
        field!(
            (ep).map_non_null(|__p| __p.derived_ptr::<D>(offset_of_field!(D, __base_1))),
            d
        )
        .read()
    );
    swap(
        (d.as_pointer()).bind_lvalue(),
        (d2.as_pointer()).bind_lvalue(),
    );
    {
        object!(g, F::constructor_2(3));
        object!(h, F::constructor_2(4));
        assign!(g = h);
        printf!(b"%d\n", { (*g.borrow()).f });
        object!(i, F::constructor_3(LvalueRef::bind(h.as_pointer())));
        (*i.borrow_mut()).__base = <E1>::default();
        printf!(b"%d %d\n", { (*i.borrow()).f }, {
            E2::two(LvalueRef::bind(field_ptr!(i.as_pointer(), __base_1)))
        });
        let arr: Value<Box<[F]>> = Rc::new(RefCell::new(
            (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        {
            F::constructor_2(arr.as_pointer().decay().offset(0), 1);
            F::constructor_2(arr.as_pointer().decay().offset(1), 2);
        };
        let _dtor_arr = DestroyGuard::new(&arr);
        printf!(b"%d\n", { (*arr.borrow())[(1) as usize].f });
    }
    let g: Value<G> = Rc::new(RefCell::new(<G>::default()));
    printf!(
        b"%d %d %d\n",
        { { (*g.borrow()).__base.__base }.a },
        { { (*g.borrow()).__base }.d },
        { (*g.borrow()).g } as i32
    );
    let mut h: H = <H>::default();
    let mut h2: H = h;
    h2.m = h.m;
    printf!(b"%d\n", h2.h as i32);
    let j: Value<J> = Rc::new(RefCell::new(<J>::default()));
    let _dtor_j = DestroyGuard::new(&j);
    object!(k, J::constructor_3(LvalueRef::bind(j.as_pointer())));
    assign!(k = j);
    printf!(b"%d %d\n", { (*k.borrow()).j } as i32, {
        E2::two(LvalueRef::bind(field_ptr!(
            field_ptr!(k.as_pointer(), __base),
            __base_1
        )))
    });
    let q: Value<K> = Rc::new(RefCell::new(<K>::default()));
    printf!(
        b"%d %ld\n",
        { Crtp_K_::twice(LvalueRef::bind(field_ptr!(q.as_pointer(), __base)),) },
        field!(
            ({ Crtp_K_::self_2(LvalueRef::bind(field_ptr!(q.as_pointer(), __base)),) })
                .as_pointer(),
            v
        )
        .read()
    );
    {
        object!(
            u,
            Uniq_int__Del_::constructor_1(libcc2rs::c_malloc(4_usize).reinterpret_cast::<i32>())
        );
        {
            Uniq_int__Del_::set(LvalueRef::bind(u.as_pointer()), 6)
        };
        ({ Uniq_int__Del_::del(LvalueRef::bind(u.as_pointer())) })
            .as_pointer()
            .write(<Del>::default());
        printf!(b"%d\n", { (*u.borrow()).p.clone() }.read());
    }
    let mut v: Ptr<Vir> = ({
        let __p = Ptr::alloc(<Vir2 as ZeroInitialization>::zero_init());
        Vir2::constructor_1(__p.clone());
        __p
    })
    .map_non_null(|__p| field_ptr!(__p, __base_1));
    printf!(b"%d\n", { Vir::f_virtual(LvalueRef::bind((v).clone()),) });
    {
        let __p = (v).clone();
        if !__p.is_null() {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    let e: Value<E1> = Rc::new(RefCell::new(<E1>::default()));
    let mut e2: E1 = *e.borrow();
    (*e.borrow_mut()) = e2;
    printf!(b"%d\n", { E1::one(LvalueRef::bind(e.as_pointer()),) });
    0
}
impl Constructor<(RvalueRef<Self>,)> for D {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
