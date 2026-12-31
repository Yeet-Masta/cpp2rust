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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_type_info {
    #[offset(0)]
    #[byte_size(8)]
    name_: Ptr<i8>,
}
impl std_type_info {
    pub fn constructor_1(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, name_).write((name).clone());
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.name_.clone());
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0);
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: Ptr<i8> = this.with(|__s| __s.name_.clone());
            'loop_: while (((c.read()) as i32) != 0) {
                'for_body: {
                    hash = ((({ hash } ^ { (((c.read()) as u8) as usize) }) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0);
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = this.with(|__s| __s.name_.clone());
        let mut b: Ptr<i8> = other.with(|__s| __s.name_.clone());
        'loop_: while (((a.read()) as i32) != 0)
            && ({ ((a.read()) as i32) } == { ((b.read()) as i32) })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ({ (((a.read()) as u8) as i32) } - { (((b.read()) as u8) as i32) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___any_construct {}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___any_value {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___any_value_VTable>,
}
pub struct std___any_value_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std___any_value>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___any_value>),
    pub __destroy: fn(Ptr<std___any_value>),
    pub clone: fn(LvalueRef<Const<std___any_value>>) -> Ptr<std___any_value>,
    pub type_: fn(LvalueRef<Const<std___any_value>>) -> LvalueRef<Const<std_type_info>>,
}
impl std___any_value {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_value>(c"St11__any_value"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___any_value>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        clone: |__this| pure_virtual_call(),
        type_: |__this| pure_virtual_call(),
    };
    pub fn clone_virtual(this: LvalueRef<Const<std___any_value>>) -> Ptr<std___any_value> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_value>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___any_value {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___any_value>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___any_value {
    fn delete_virtual(__p: Ptr<std___any_value>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___any_value {
    fn destroy_virtual(this: LvalueRef<std___any_value>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___any_value {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_value>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
}
impl Destructible for std___any_value {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl std___any_holder_P_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        std___any_value::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_P_::__VTABLE_0));
        P::constructor_1(field_ptr!(this, value), (args_1.read()), (args_2.read()));
    }
}
impl std___any_holder_P_ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<P>>,
    ) {
        let args = args.const_cast();
        std___any_value::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_P_::__VTABLE_0));
        field!(this, value).write((*args.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___any_holder_P_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___any_value,
    #[offset(8)]
    #[byte_size(8)]
    pub value: P,
}
impl std___any_holder_P_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_P_>(c"St12__any_holderI1PE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___any_holder_P_>(offset_of_field!(std___any_holder_P_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_P_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___any_value>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___any_holder_P_>(offset_of_field!(std___any_holder_P_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___any_holder_P_>(offset_of_field!(std___any_holder_P_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| {
            std___any_holder_P_::clone(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___any_holder_P_>(offset_of_field!(
                    std___any_holder_P_,
                    __base
                )),
            ))
        },
        type_: |__this| {
            std___any_holder_P_::type_(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___any_holder_P_>(offset_of_field!(
                    std___any_holder_P_,
                    __base
                )),
            ))
        },
    };
    pub fn clone_virtual(this: LvalueRef<Const<std___any_holder_P_>>) -> Ptr<std___any_value> {
        std___any_value::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_holder_P_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___any_value> for std___any_holder_P_ {
    fn upcast(__p: Ptr<std___any_holder_P_>) -> Ptr<std___any_value> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___any_holder_P_> for std___any_value {
    fn downcast(__p: Ptr<std___any_value>) -> Ptr<std___any_holder_P_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___any_holder_P_>(offset_of_field!(std___any_holder_P_, __base))
        })
    }
}
impl Polymorphic for std___any_holder_P_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___any_holder_P_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___any_holder_P_ {
    fn delete_virtual(__p: Ptr<std___any_holder_P_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___any_holder_P_ {
    fn destroy_virtual(this: LvalueRef<std___any_holder_P_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_P_ {
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___any_value> {
        let this = this.const_cast();
        return ({
            let __p = Ptr::alloc(<std___any_holder_P_ as ZeroInitialization>::zero_init());
            std___any_holder_P_::constructor_1_2(
                __p.clone(),
                <std___any_construct>::default(),
                LvalueRef::bind(field_ptr!(this, value)),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"1P")) }).const_cast(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_holder_P_>>) {
        let _a0 = _a0.const_cast();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_P_::__VTABLE_0));
        field!(this, value).write(_a0.with(|__s| __s.value));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___any_holder_P_>) {
        let _a0 = _a0.as_pointer();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_P_::__VTABLE_0));
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
    }
}
impl std_any {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        _a0: Tag<P>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        let _a0: Value<Tag<P>> = Rc::new(RefCell::new(_a0));
        field!(this, value_).write(
            ({
                let __p = Ptr::alloc(<std___any_holder_P_ as ZeroInitialization>::zero_init());
                std___any_holder_P_::constructor_1_1(
                    __p.clone(),
                    <std___any_construct>::default(),
                    RvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                );
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_any {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<std___any_value>,
}
impl std_any {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std_any>>) {
        let other = other.const_cast();
        field!(this, value_).write(if (other.with(|__s| __s.value_.clone())).is_null() {
            Ptr::<std___any_value>::null()
        } else {
            ({
                std___any_value::clone_virtual(LvalueRef::bind(
                    other.with(|__s| __s.value_.clone()),
                ))
            })
        });
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_any>) {
        let other = other.as_pointer();
        field!(this, value_).write(other.with(|__s| __s.value_.clone()));
        field!(other, value_).write(Ptr::<std___any_value>::null());
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.value_.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
        field!(this, value_).write(Ptr::<std___any_value>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_any>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut value: Ptr<std___any_value> = this.with(|__s| __s.value_.clone());
        field!(this, value_).write(other.with(|__s| __s.value_.clone()));
        field!(other, value_).write((value).clone());
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(if (this.with(|__s| __s.value_.clone())).is_null() {
            (({ type_info_of_0(Ptr::<i8>::from_string_literal(b"v")) }).const_cast())
        } else {
            (({
                std___any_value::type__virtual(LvalueRef::bind(this.with(|__s| __s.value_.clone())))
            })
            .const_cast())
        });
    }
    pub fn __get_17_struct_P(this: LvalueRef<Const<Self>>) -> Ptr<P> {
        let this = this.const_cast();
        let mut holder: Ptr<std___any_holder_P_> = {
            let __p = this.with(|__s| __s.value_.clone());
            if __p.is_null() {
                Ptr::<std___any_holder_P_>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<std___any_holder_P_>())
                    .map_or(Ptr::<std___any_holder_P_>::null(), |__r| {
                        *__r.downcast().unwrap()
                    })
            }
        };
        return if (holder).is_null() {
            Ptr::<P>::null()
        } else {
            (field_ptr!(holder, value))
        };
    }
}
impl Destructible for std_any {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_any::reset(LvalueRef::bind(this.clone())) });
    }
}
impl CopyAssignable for std_any {
    fn copy_assign(this: LvalueRef<Self>, other: LvalueRef<Const<std_any>>) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        let other = other.const_cast();
        object!(
            copy,
            std_any::constructor_2(LvalueRef::bind((other).clone()))
        );
        ({
            std_any::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(copy.as_pointer()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_any {
    fn move_assign(this: LvalueRef<Self>, other: RvalueRef<std_any>) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(
            moved,
            std_any::constructor_3(RvalueRef::bind((other).clone()))
        );
        ({
            std_any::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(moved.as_pointer()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_any {
    fn default() -> Self {
        {
            std_any {
                value_: Ptr::<std___any_value>::null(),
            }
        }
    }
}
pub fn make_any_1(__return: Ptr<std_any>, args_0: RvalueRef<i32>, args_1: RvalueRef<i32>) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    std_any::constructor_5_1(
        __return.clone(),
        Tag::new(),
        RvalueRef::bind((args_0).clone()),
        RvalueRef::bind((args_1).clone()),
    );
    return;
}
pub fn any_cast_2(mut any: Ptr<std_any>) -> Ptr<P> {
    return if (any).is_null() {
        Ptr::<P>::null()
    } else {
        ({ std_any::__get_17_struct_P(LvalueRef::bind((any).clone())) })
    };
}
pub fn any_cast_3(any: LvalueRef<std_any>) -> LvalueRef<P> {
    let any = any.as_pointer();
    let mut value: Ptr<P> = ({ any_cast_2((any).clone()) });
    if (value).is_null() {
        std::process::abort();
    }
    return LvalueRef::bind(value);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_nullopt_t {}
impl std_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {}
}
impl std_optional_P_ {
    pub fn constructor_9_1(
        this: Ptr<Self>,
        _a0: Tag<()>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        field!(this, value_).write({
            let __p = Ptr::alloc(<P as ZeroInitialization>::zero_init());
            P::constructor_1(__p.clone(), (args_1.read()), (args_2.read()));
            __p
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_optional_P_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<P>,
}
impl std_optional_P_ {
    pub fn operator_arrow_24(this: LvalueRef<Self>) -> Ptr<P> {
        let this = this.as_pointer();
        return this.with(|__s| __s.value_.clone());
    }
}
impl Destructible for std_optional_P_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.value_.clone()).delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable {}
impl std_cpp2rust_optional_unusable {}
impl std_optional_P_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
libcc2rs::shared_static!(
    pub static variant_npos_4: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
impl std_variant_int__P_ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        _a0: Tag<P>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        let _a0: Value<Tag<P>> = Rc::new(RefCell::new(_a0));
        field!(this, __all).write(<std___cpp2rust_alternatives_0__int__P_>::default());
        field!(this, index_).write(({ __cpp2rust_index_among_5() }));
        let __rhs = {
            let __p = Ptr::alloc(<P as ZeroInitialization>::zero_init());
            P::constructor_1(__p.clone(), (args_1.read()), (args_2.read()));
            __p
        };
        ({
            __cpp2rust_alternative_6(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(__rhs);
    }
}
impl std_variant_int__P_ {
    pub fn constructor_7_2(
        this: Ptr<Self>,
        _a0: Tag<()>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        field!(this, __all).write(<std___cpp2rust_alternatives_0__int__P_>::default());
        field!(this, index_).write((1_u64 as usize));
        let __rhs = {
            let __p = Ptr::alloc(<P as ZeroInitialization>::zero_init());
            P::constructor_1(__p.clone(), (args_1.read()), (args_2.read()));
            __p
        };
        ({
            __cpp2rust_alternative_6(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(__rhs);
    }
}
libcc2rs::shared_static!(
    static __copies_7: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __moves_10: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __copy_assigns_13: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
libcc2rs::shared_static!(
    static __move_assigns_16: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_variant_int__P_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __all: std___cpp2rust_alternatives_0__int__P_,
    #[offset(16)]
    index_: usize,
}
impl std_variant_int__P_ {
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.index_);
    }
    fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({ __cpp2rust_alternative_19(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .delete();
                ({ __cpp2rust_alternative_19(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(Ptr::<i32>::null());
            } else {
                ({ std_variant_int__P_::__destroy_20_1(LvalueRef::bind(this.clone())) });
            }
        }
    }
    fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({
                    __cpp2rust_alternative_6(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .read())
                .delete();
                ({
                    __cpp2rust_alternative_6(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(Ptr::<P>::null());
            } else {
                ({ std_variant_int__P_::__destroy_20_2(LvalueRef::bind(this.clone())) });
            }
        }
    }
    fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
}
impl Destructible for std_variant_int__P_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_variant_int__P_::__destroy_20_0(LvalueRef::bind(this.clone())) });
    }
}
libcc2rs::shared_static!(
    pub static __cpp2rust_count_20: Value<usize> = Rc::new(RefCell::new(
        ((false as usize) as usize)
            .wrapping_add((((true as usize) as usize).wrapping_add(0_usize) as usize)),
    ));
);
pub fn __cpp2rust_index_among_5() -> usize {
    {
        return (1_usize).wrapping_add((({ __cpp2rust_index_among_23() }) as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_23() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_alternatives_0__int__P_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_alternatives_1__P_,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<i32>,
}
impl Upcast<std___cpp2rust_alternatives_1__P_> for std___cpp2rust_alternatives_0__int__P_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__int__P_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__P_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__P_> for std___cpp2rust_alternatives_1__P_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_1__P_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__int__P_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_0__int__P_>(offset_of_field!(
                std___cpp2rust_alternatives_0__int__P_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_0__int__P_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__int__P_>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__P_> for std___cpp2rust_alternatives_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__int__P_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__P_>(offset_of_field!(
                std___cpp2rust_alternatives_1__P_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_alternatives_0__int__P_>(offset_of_field!(
                std___cpp2rust_alternatives_0__int__P_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_0__int__P_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__int__P_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_0__int__P_ {
                __base: <std___cpp2rust_alternatives_1__P_>::default(),
                value: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_alternatives_1__P_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_alternatives_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<P>,
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_1__P_ {
    fn upcast(__p: Ptr<std___cpp2rust_alternatives_1__P_>) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_1__P_> for std___cpp2rust_alternatives_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__P_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__P_>(offset_of_field!(
                std___cpp2rust_alternatives_1__P_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_1__P_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__P_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_1__P_ {
                __base: <std___cpp2rust_alternatives_2_>::default(),
                value: Ptr::<P>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std___cpp2rust_alternatives_2_ {}
impl std___cpp2rust_alternatives_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_2_ {
    fn default() -> Self {
        { std___cpp2rust_alternatives_2_ {} }
    }
}
pub fn __cpp2rust_alternative_6(
    all: LvalueRef<std___cpp2rust_alternatives_1__P_>,
) -> LvalueRef<Ptr<P>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_19(
    all: LvalueRef<std___cpp2rust_alternatives_0__int__P_>,
) -> LvalueRef<Ptr<i32>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
impl std_variant_int__P_ {}
impl std_variant_int__P_ {}
pub fn get_24(v: LvalueRef<std_variant_int__P_>) -> LvalueRef<P> {
    let v = v.as_pointer();
    if (({ std_variant_int__P_::index(LvalueRef::bind((v).clone())) }) != (1_u64 as usize)) {
        std::process::abort();
    }
    return LvalueRef::bind(
        (({ __cpp2rust_alternative_6(LvalueRef::bind(field_ptr!(field_ptr!(v, __all), __base))) })
            .as_pointer()
            .read()),
    );
}
pub fn get_25(v: LvalueRef<std_variant_int__P_>) -> LvalueRef<P> {
    let v = v.as_pointer();
    return LvalueRef::bind(({ get_24(LvalueRef::bind((v).clone())) }).as_pointer());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl P {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32, mut y: i32) {
        field!(this, x).write(x);
        field!(this, y).write(y);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(o, (std_optional_P_), |o| {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_optional_P_::constructor_9_1(
            o.clone(),
            Tag::new(),
            RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(1)))),
            RvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(2)))),
        )
    });
    object!(v, (std_variant_int__P_), |v| {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_int__P_::constructor_5_1(
            v.clone(),
            Tag::new(),
            RvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(3)))),
            RvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(4)))),
        )
    });
    object!(w, (std_variant_int__P_), |w| {
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_int__P_::constructor_7_2(
            w.clone(),
            Tag::new(),
            RvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(5)))),
            RvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(6)))),
        )
    });
    object!(a, (std_any), |a| {
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_any::constructor_5_1(
            a.clone(),
            Tag::new(),
            RvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(7)))),
            RvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(8)))),
        )
    });
    object!(b, (std_any), |b| {
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_8 = Rc::new(RefCell::new(9)));
            temporary!(__tmp_9 = Rc::new(RefCell::new(10)));
            make_any_1(
                b.clone(),
                RvalueRef::bind(__tmp_8.as_pointer()),
                RvalueRef::bind(__tmp_9.as_pointer()),
            )
        })
    });
    printf!(
        b"%d %d %d %d %d\n",
        ({ std_optional_P_::operator_arrow_24(LvalueRef::bind(o.as_pointer()),) })
            .with(|__s| __s.x),
        ({ get_25(LvalueRef::bind(v.as_pointer()),) })
            .as_pointer()
            .with(|__s| __s.y),
        ({ get_24(LvalueRef::bind(w.as_pointer()),) })
            .as_pointer()
            .with(|__s| __s.x),
        ({ any_cast_3(LvalueRef::bind(a.as_pointer()),) })
            .as_pointer()
            .with(|__s| __s.y),
        ({ any_cast_2((b.as_pointer()),) }).with(|__s| __s.x)
    );
    0
}
pub fn type_info_of_0(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_26> = (*first_27.with(Value::clone).borrow()).clone();
        'loop_: while !((node).is_null()) {
            'for_body: {
                if ({
                    let mut __it1 =
                        ({ std_type_info::name(LvalueRef::bind(field_ptr!(node, info))) })
                            .to_c_string_iterator();
                    let mut __it2 = (name).to_c_string_iterator();
                    loop {
                        let __c1 = __it1.next();
                        let __c2 = __it2.next();
                        if __c1 != __c2 {
                            break (__c1.unwrap_or(0) as u8 as i32)
                                - (__c2.unwrap_or(0) as u8 as i32);
                        }
                        if __c1.is_none() {
                            break 0;
                        }
                    }
                } == 0)
                {
                    return LvalueRef::bind(field_ptr!(node, info));
                }
            }
            node = node.with(|__s| __s.next.clone());
        }
    }
    let __rhs = {
        let __p = Ptr::alloc(<Node_26 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_27.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_27.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_27.with(Value::clone).borrow()), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_26 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_26>,
}
libcc2rs::shared_static!(
    static first_27: Value<Ptr<Node_26>> = Rc::new(RefCell::new(Ptr::<Node_26>::null()));
);
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_optional_P_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_P_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_P_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_P_::move_assign is never defined")
    }
}
impl CopyAssignable for std_variant_int__P_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__P_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_int__P_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__P_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = variant_npos_4.with(|_| ());
    let _ = __copies_7.with(|_| ());
    let _ = __moves_10.with(|_| ());
    let _ = __copy_assigns_13.with(|_| ());
    let _ = __move_assigns_16.with(|_| ());
    let _ = __cpp2rust_count_20.with(|_| ());
}
