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
pub struct std_default_delete_Value_ {}
impl std_default_delete_Value_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Value_>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((16usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Rc_ {}
impl std_default_delete_Rc_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Rc_>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((16usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Rc_>,
}
impl std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Rc_>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Rc_>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Rc_> =
            Rc::new(RefCell::new(<std_default_delete_Rc_>::default()));
        std_default_delete_Rc_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Value_>,
        _a1: LvalueRef<std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Value_>,
}
impl std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_ {
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Value_>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Value_> =
            Rc::new(RefCell::new(<std_default_delete_Value_>::default()));
        std_default_delete_Value_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_Value__std_default_delete_Value__ {
    pub fn constructor_7_1(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Rc__std_default_delete_Rc__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_Rc__std_default_delete_Rc__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Value__std_default_delete_Value__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_,
}
impl std_unique_ptr_Value__std_default_delete_Value__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Value_> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
}
impl Destructible for std_unique_ptr_Value__std_default_delete_Value__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Value_ptr__std_default_delete_Value___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Value_>::null());
    }
}
impl std_unique_ptr_Rc__std_default_delete_Rc__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Rc_>) {
        std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Rc__std_default_delete_Rc__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_,
}
impl std_unique_ptr_Rc__std_default_delete_Rc__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<Rc_> {
        let this = this.as_pointer();
        let mut p: Ptr<Rc_> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<Rc_>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Rc__std_default_delete_Rc__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Rc_ptr__std_default_delete_Rc___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Rc_>::null());
    }
}
pub fn make_unique_0(__return: Ptr<std_unique_ptr_Rc__std_default_delete_Rc__>) {
    std_unique_ptr_Rc__std_default_delete_Rc__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Rc_>::zero_init());
        Rc_::constructor_1(__p.clone());
        __p
    });
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Vec_ {
    #[offset(0)]
    pub x: f32,
    #[offset(4)]
    pub y: f32,
}
impl Vec_ {
    pub fn constructor_1(this: Ptr<Self>, mut a: f32, mut b: f32) {
        field!(this, x).write(a);
        field!(this, y).write(b);
    }
    pub fn operator_add(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Vec_>>) -> Vec_ {
        let this = this.const_cast();
        let o = o.const_cast();
        return {
            let __v: Value<Vec_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Vec_::constructor_1(
                __v.as_pointer(),
                ({ this.with(|__s| __s.x) } + { o.with(|__s| __s.x) }),
                ({ this.with(|__s| __s.y) } + { o.with(|__s| __s.y) }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(20)]
pub struct Box_ {
    #[offset(0)]
    #[byte_size(8)]
    pub lo: Vec_,
    #[offset(8)]
    #[byte_size(8)]
    pub hi: Vec_,
    #[offset(16)]
    pub n: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Option_ {
    #[offset(0)]
    #[byte_size(32)]
    pub name: Vec<i8>,
    #[offset(32)]
    pub v: i32,
}
impl Option_ {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Option_>) {
        let _a0 = _a0.as_pointer();
        field!(this, name).write(field!(_a0, name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, name).write(vec![0]);
        field!(this, v).write(0_i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct String_ {
    #[offset(0)]
    #[byte_size(32)]
    s: Vec<i8>,
}
impl String_ {
    pub fn constructor_1(this: Ptr<Self>, mut c: Ptr<i8>) {
        field!(this, s).write({
            let mut __bytes = (c).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn c(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, s).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<String_>) {
        let _a0 = _a0.as_pointer();
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Value_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Value__VTable>,
    #[offset(8)]
    pub v: i32,
}
pub struct Value__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Value_>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Value_>),
    pub get: fn(LvalueRef<Value_>) -> i32,
}
impl Value_ {
    const __VTABLE_0: Value__VTable = Value__VTable {
        __type: TypeInfo::of::<Value_>(c"5Value"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Value_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        get: |__this| Value_::get(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn get_virtual(this: LvalueRef<Value_>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().get;
        __f(this)
    }
}
impl Polymorphic for Value_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Value_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Value_ {
    fn delete_virtual(__p: Ptr<Value_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Value_ {
    pub fn get(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.v);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Value_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Value_::__VTABLE_0));
        field!(this, v).write(_a0.with(|__s| __s.v));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Value_::__VTABLE_0));
        field!(this, v).write(0_i32);
    }
}
impl Destructible for Value_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Value_::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Rc_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Value_,
}
impl Rc_ {
    const __VTABLE_0: Value__VTable = Value__VTable {
        __type: TypeInfo::of::<Rc_>(c"2Rc"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Rc_>(offset_of_field!(Rc_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Rc_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Value_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Rc_>(offset_of_field!(Rc_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        get: |__this| {
            Rc_::get(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<Rc_>(offset_of_field!(Rc_, __base)),
            ))
        },
    };
    pub fn get_virtual(this: LvalueRef<Rc_>) -> i32 {
        Value_::get_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<Value_> for Rc_ {
    fn upcast(__p: Ptr<Rc_>) -> Ptr<Value_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Rc_> for Value_ {
    fn downcast(__p: Ptr<Value_>) -> Ptr<Rc_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Rc_>(offset_of_field!(Rc_, __base)))
    }
}
impl Polymorphic for Rc_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Rc_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Rc_ {
    fn delete_virtual(__p: Ptr<Rc_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Rc_ {
    pub fn get(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 9;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Rc_>>) {
        let _a0 = _a0.const_cast();
        Value_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rc_::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Rc_>) {
        let _a0 = _a0.as_pointer();
        Value_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rc_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Value_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rc_::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Iterator_ {
    #[offset(0)]
    pub i: i32,
}
impl Iterator_ {
    pub fn next(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return (field!(this, i).with_mut(|__v| __v.postfix_inc()) < 3);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Constructor_ {
    #[offset(0)]
    pub k: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Result_ {
    #[offset(0)]
    pub ok: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Some_ {
    #[offset(0)]
    pub s: i32,
}
pub type Default_ = u32;
pub const Default__None: Default_ = 0;
pub const Default__Ok: Default_ = 1;
pub const Default__Err: Default_ = 2;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Write_ {
    #[offset(0)]
    pub w: i32,
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Clone_ {}
impl Clone_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Clone_>>) {
        let _a0 = _a0.const_cast();
        printf!(b"cc ");
    }
}
impl Default for Clone_ {
    fn default() -> Self {
        { Clone_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Drop_ {}
impl Destructible for Drop_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~Drop ");
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct UniquePtr_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub t: Ptr<i32>,
}
impl UniquePtr_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut t: Ptr<i32>) {
        field!(this, t).write((t).clone());
    }
}
impl Destructible for UniquePtr_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.t.clone()).delete();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, (CxxVector<Vec_>), |v| CxxVector::construct((v), ()));
    {
        temporary!(__tmp_0: Value<Vec_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Vec_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (&mut v),
            ({
                temporary!(
                    __tmp_0,
                    Vec_::constructor_1(__tmp_0.as_pointer(), 3_f32, 4_f32)
                );
                Vec_::operator_add(
                    LvalueRef::bind(temporary!(
                        __tmp_1,
                        Vec_::constructor_1(__tmp_1.as_pointer(), 1_f32, 2_f32)
                    )),
                    LvalueRef::bind(__tmp_0.as_pointer()),
                )
            }),
        )
    };
    object!(b, (Box_), |b| {
        Vec_::constructor_1(field_ptr!(b.clone(), lo), 0_f32, 0_f32);
        Vec_::constructor_1(field_ptr!(b.clone(), hi), 1_f32, 1_f32);
        (field_ptr!(b.clone(), n)).write(3);
    });
    let o: Value<Option_> = Rc::new(RefCell::new(Option_ {
        name: {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"n")).to_c_bytes();
            __bytes.push(0);
            __bytes
        },
        v: 4,
    }));
    let _dtor_o = DestroyGuard::new(&o);
    object!(
        s,
        String_::constructor_1(Ptr::<i8>::from_string_literal(b"str"))
    );
    let k: Value<i32> = Rc::new(RefCell::new(5));
    let mut p: Ptr_ = Ptr_ {
        p: (k.as_pointer()),
    };
    p.p.write(6);
    object!(r, (std_unique_ptr_Value__std_default_delete_Value__), |r| {
        temporary!(__tmp_2: Value<std_unique_ptr_Rc__std_default_delete_Rc__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_unique_ptr_Value__std_default_delete_Value__::constructor_7_1(
            r.clone(),
            RvalueRef::bind(temporary!(
                __tmp_2,
                ({ make_unique_0(__tmp_2.as_pointer(),) })
            )),
        )
    });
    let it: Value<Iterator_> = Rc::new(RefCell::new(Iterator_ { i: 0 }));
    let mut c: i32 = 0;
    'loop_: while ({ Iterator_::next(LvalueRef::bind(it.as_pointer())) }) {
        c.postfix_inc();
    }
    let mut q: Constructor_ = Constructor_ { k: 1 };
    let mut res: Result_ = Result_ { ok: 2 };
    let mut so: Some_ = Some_ { s: 3 };
    let mut d: Default_ = Default__Err;
    let mut w: Write_ = Write_ { w: 4 };
    let c1: Value<Clone_> = Rc::new(RefCell::new(<Clone_>::default()));
    object!(c2, Clone_::constructor_2(LvalueRef::bind(c1.as_pointer())));
    let dd: Value<Drop_> = Rc::new(RefCell::new(<Drop_>::default()));
    let _dtor_dd = DestroyGuard::new(&dd);
    object!(u, UniquePtr_int_::constructor_1(Ptr::alloc(8)));
    let m: Value<Map<Vec<i8>, (Value<Vec<i8>>, Value<Option_>)>> =
        Rc::new(RefCell::new(Map::new()));
    let _dtor_m = DestroyGuard::new(&m);
    {
        temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assign!(
            *match (temporary!(
                __tmp_4 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            ),)
            {
                (__tmp_3,) => {
                    ({
                        (*m.borrow_mut())
                            .subscript_move((__tmp_3), || <Option_>::default_constructed())
                    })
                }
            } = o
        )
    };
    {
        temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%zu %g %d %s%d %s %d %d %d %d %d %d %d %d %d %d\n",
            (v).size(),
            ((v).element((0_usize)).with(|__s| __s.y) as f64),
            { (*b.borrow()).n },
            (field_ref!(
                match (temporary!(
                    __tmp_6 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                ),)
                {
                    (__tmp_5,) => {
                        ({
                            (*m.borrow_mut())
                                .subscript_move((__tmp_5), || <Option_>::default_constructed())
                        })
                    }
                },
                name
            )
            .decay()),
            { (*o.borrow()).v },
            ({ String_::c(LvalueRef::bind(s.as_pointer()),) }),
            { (*k.borrow()) },
            ({
                Value_::get_virtual(LvalueRef::bind(
                    ({
                        std_unique_ptr_Value__std_default_delete_Value__::operator_arrow(
                            LvalueRef::bind(r.as_pointer()),
                        )
                    }),
                ))
            }),
            c,
            q.k,
            res.ok,
            so.s,
            (d as i32),
            w.w,
            ({ (*u.borrow()).t.clone() }.read()),
            (Default__None as i32)
        )
    };
    0
}
impl Constructor<()> for Option_ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        Option_::constructor_1(__return.clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Vec_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl MoveAssignable for std_unique_ptr_Rc__std_default_delete_Rc__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Rc__std_default_delete_Rc__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Value__std_default_delete_Value__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Value__std_default_delete_Value__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
