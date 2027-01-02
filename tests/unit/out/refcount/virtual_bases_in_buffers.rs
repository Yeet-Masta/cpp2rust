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
        return field!(this, name_).cloned();
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0;
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: Ptr<i8> = field!(this, name_).cloned();
            'loop_: while ((c.read()) as i32) != 0 {
                'for_body: {
                    hash = (({ hash } ^ { ((c.read()) as u8) as usize }) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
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
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0;
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = field!(this, name_).cloned();
        let mut b: Ptr<i8> = field!(other, name_).cloned();
        'loop_: while (((a.read()) as i32) != 0) && ({ (a.read()) as i32 } == { (b.read()) as i32 })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return { ((a.read()) as u8) as i32 } - { ((b.read()) as u8) as i32 };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_t {}
thread_local!(
    pub static in_place_0: Value<std_in_place_t> =
        Rc::new(RefCell::new(<std_in_place_t>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_1_ {}
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
thread_local!(
    pub static in_place_index_2: Value<std_in_place_index_t_1_> =
        Rc::new(RefCell::new(<std_in_place_index_t_1_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___any_construct {}
thread_local!(
    pub static value_3: Value<i8> = Rc::new(RefCell::new(0_i8));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___any_tag_D_ {}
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
    pub tag: fn(LvalueRef<Const<std___any_value>>) -> Ptr<i8>,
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
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        clone: |__this| pure_virtual_call(),
        tag: |__this| pure_virtual_call(),
        type_: |__this| pure_virtual_call(),
    };
    pub fn clone_virtual(this: LvalueRef<Const<std___any_value>>) -> Ptr<std___any_value> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn tag_virtual(this: LvalueRef<Const<std___any_value>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().tag;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_value>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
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
impl std___any_holder_D_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: std___any_construct, args: RvalueRef<D>) {
        let args = args.as_pointer();
        std___any_value::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_D_::__VTABLE_0));
        D::constructor_3(field_ptr!(this, value), RvalueRef::bind((args).clone()));
    }
}
impl std___any_holder_D_ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<D>>,
    ) {
        let args = args.const_cast();
        std___any_value::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_D_::__VTABLE_0));
        D::constructor_2(field_ptr!(this, value), LvalueRef::bind((args).clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(208)]
pub struct std___any_holder_D_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___any_value,
    #[offset(8)]
    #[byte_size(192)]
    pub value: D,
}
impl std___any_holder_D_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_D_>(c"St12__any_holderI1DE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___any_holder_D_>(offset_of_field!(std___any_holder_D_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_D_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___any_holder_D_>(offset_of_field!(std___any_holder_D_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___any_holder_D_>(offset_of_field!(std___any_holder_D_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| {
            std___any_holder_D_::clone(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___any_holder_D_>(offset_of_field!(
                    std___any_holder_D_,
                    __base
                )),
            ))
        },
        tag: |__this| {
            std___any_holder_D_::tag(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___any_holder_D_>(offset_of_field!(
                    std___any_holder_D_,
                    __base
                )),
            ))
        },
        type_: |__this| {
            std___any_holder_D_::type_(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___any_holder_D_>(offset_of_field!(
                    std___any_holder_D_,
                    __base
                )),
            ))
        },
    };
    pub fn clone_virtual(this: LvalueRef<Const<std___any_holder_D_>>) -> Ptr<std___any_value> {
        std___any_value::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn tag_virtual(this: LvalueRef<Const<std___any_holder_D_>>) -> Ptr<i8> {
        std___any_value::tag_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_holder_D_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___any_holder_D_ {
    fn delete_virtual(__p: Ptr<std___any_holder_D_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___any_holder_D_ {
    fn destroy_virtual(this: LvalueRef<std___any_holder_D_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_D_ {
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___any_value> {
        let this = this.const_cast();
        return ({
            let __p = Ptr::alloc(<std___any_holder_D_ as ZeroInitialization>::zero_init());
            std___any_holder_D_::constructor_1_2(
                __p.clone(),
                <std___any_construct>::default(),
                LvalueRef::bind(field_ptr!(this, value)),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    pub fn tag(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return value_3.with(|v| v.as_pointer());
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_4(Ptr::<i8>::from_string_literal(b"1D")) }).const_cast(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_holder_D_>>) {
        let _a0 = _a0.const_cast();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_D_::__VTABLE_0));
        D::constructor_2(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___any_holder_D_>) {
        let _a0 = _a0.as_pointer();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_D_::__VTABLE_0));
        D::constructor_3(
            field_ptr!(this, value),
            RvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
}
impl std_any {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<D>) {
        let value = value.as_pointer();
        field!(this, value_).write(
            ({
                let __p = Ptr::alloc(<std___any_holder_D_ as ZeroInitialization>::zero_init());
                std___any_holder_D_::constructor_1_1(
                    __p.clone(),
                    <std___any_construct>::default(),
                    RvalueRef::bind((value).clone()),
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
        field!(this, value_).write(if (field!(other, value_).cloned()).is_null() {
            Ptr::<std___any_value>::null()
        } else {
            { std___any_value::clone_virtual(LvalueRef::bind(field!(other, value_).cloned())) }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_any>) {
        let other = other.as_pointer();
        field!(this, value_).write(field!(other, value_).cloned());
        field!(other, value_).write(Ptr::<std___any_value>::null());
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, value_).cloned();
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
        let mut value: Ptr<std___any_value> = field!(this, value_).cloned();
        field!(this, value_).write(field!(other, value_).cloned());
        field!(other, value_).write((value).clone());
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, value_).cloned()).is_null());
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(if (field!(this, value_).cloned()).is_null() {
            ({ type_info_of_4(Ptr::<i8>::from_string_literal(b"v")) }).const_cast()
        } else {
            ({ std___any_value::type__virtual(LvalueRef::bind(field!(this, value_).cloned())) })
                .const_cast()
        });
    }
    pub fn __get_17_struct_D(this: LvalueRef<Const<Self>>) -> Ptr<D> {
        let this = this.const_cast();
        {
            if (!((field!(this, value_).cloned()).is_null()))
                && ({
                    { std___any_value::tag_virtual(LvalueRef::bind(field!(this, value_).cloned())) }
                } == { value_3.with(|v| v.as_pointer()) })
            {
                return field_ptr!(
                    (field!(this, value_).cloned()).map_non_null(|__p| __p
                        .derived_ptr::<std___any_holder_D_>(offset_of_field!(
                            std___any_holder_D_,
                            __base
                        ))),
                    value
                );
            }
        }
        return Ptr::<D>::null();
    }
}
impl Destructible for std_any {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_any::reset(LvalueRef::bind(this.clone()))
        };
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
        {
            std_any::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(copy.as_pointer()),
            )
        };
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
        {
            std_any::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(moved.as_pointer()),
            )
        };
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
pub fn any_cast_5(mut any: Ptr<std_any>) -> Ptr<D> {
    return if (any).is_null() {
        Ptr::<D>::null()
    } else {
        { std_any::__get_17_struct_D(LvalueRef::bind((any).clone())) }
    };
}
pub fn any_cast_6(any: LvalueRef<std_any>) -> LvalueRef<D> {
    let any = any.as_pointer();
    let mut value: Ptr<D> = { any_cast_5((any).clone()) };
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
impl std_optional_D_ {
    pub fn constructor_9_1(this: Ptr<Self>, mut _a0: std_in_place_t) {
        std_cpp2rust_optional_storage_D__false_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
        );
    }
}
thread_local!(
    static trivial__8: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(208)]
pub struct std_optional_D_ {
    #[offset(0)]
    #[byte_size(208)]
    pub __base: std_cpp2rust_optional_storage_D__false_,
}
impl std_optional_D_ {
    pub fn operator_arrow_23(this: LvalueRef<Self>) -> Ptr<D> {
        let this = this.as_pointer();
        return (anon_7::value_(field_ptr!(field_ptr!(this, __base), anon_7))).clone();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_true_ {}
impl std_cpp2rust_optional_unusable_true_ {}
thread_local!(
    pub static cpp2rust_is_trivial_optional_9: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_t {}
impl std_cpp2rust_optional_storage_D__false_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std_in_place_t) {
        field!(this, anon_7).write(<anon_7 as ZeroInitialization>::zero_init());
        D::constructor_1(anon_7::value_(field_ptr!(this, anon_7)));
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(200)]
pub struct anon_7 {
    #[offset(0)]
    #[byte_size(200)]
    #[array_len(200)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(8)]
    #[byte_size(192)]
    pub value_: D,
}
impl anon_7 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<D> {
        field_ptr!(this, value_)
    }
}
impl Default for anon_7 {
    fn default() -> Self {
        <anon_7 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(208)]
pub struct std_cpp2rust_optional_storage_D__false_ {
    #[offset(0)]
    #[byte_size(200)]
    pub anon_7: anon_7,
    #[offset(200)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_D__false_ {}
impl Destructible for std_cpp2rust_optional_storage_D__false_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, has_value_).read() {
            D::destroy_virtual(LvalueRef::bind(
                (anon_7::value_(field_ptr!(this, anon_7))).clone(),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_7)));
    }
}
impl std_optional_D_ {}
thread_local!(
    pub static variant_npos_15: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_variant_int__NV_ {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<NV>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_true__int__NV_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_2.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
thread_local!(
    static __trivial_16: Value<bool> = Rc::new(RefCell::new((true) && (false)));
);
thread_local!(
    static __copies_19: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_22: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_25: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_28: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(80)]
pub struct std_variant_int__NV_ {
    #[offset(0)]
    #[byte_size(80)]
    pub __base: std___cpp2rust_variant_storage_true__int__NV_,
}
impl std_variant_int__NV_ {
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if { std_variant_int__NV_::valueless_by_exception(LvalueRef::bind(this.clone())) } {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
}
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_18: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (true),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_17: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
impl std___cpp2rust_union_true__int__NV_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_1_, args: RvalueRef<NV>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_true__int__NV_ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_true__NV_::construct_1(
            std___cpp2rust_union_true__int__NV_::rest(this.clone()),
            in_place_index_1.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(72)]
pub struct std___cpp2rust_union_true__int__NV_ {
    #[offset(0)]
    #[byte_size(72)]
    #[array_len(72)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(8)]
    #[byte_size(64)]
    pub rest: std___cpp2rust_union_true__NV_,
}
impl std___cpp2rust_union_true__int__NV_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true__NV_> {
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_true__int__NV_ {}
impl std___cpp2rust_union_true__NV_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<NV>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_true__NV_ as ZeroInitialization>::zero_init());
        NV::constructor_3(
            std___cpp2rust_union_true__NV_::first(this.clone()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(64)]
pub struct std___cpp2rust_union_true__NV_ {
    #[offset(0)]
    #[byte_size(64)]
    #[array_len(64)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(8)]
    #[byte_size(48)]
    pub first: NV,
}
impl std___cpp2rust_union_true__NV_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<NV> {
        field_ptr!(this, first)
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__NV_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct std___cpp2rust_union_true_ {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true_ {}
pub fn __cpp2rust_alternative_41(
    all: LvalueRef<std___cpp2rust_union_true__int__NV_>,
) -> LvalueRef<NV> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_42(LvalueRef::bind(
                    (std___cpp2rust_union_true__int__NV_::rest(all.clone())).clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_42(all: LvalueRef<std___cpp2rust_union_true__NV_>) -> LvalueRef<NV> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind((std___cpp2rust_union_true__NV_::first(all.clone())).clone());
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_true__int__NV_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_1_,
        args: RvalueRef<NV>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_true__int__NV_::construct_1(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        field!(this, __index).write(1_u64 as u8);
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(80)]
pub struct std___cpp2rust_variant_storage_true__int__NV_ {
    #[offset(0)]
    #[byte_size(72)]
    pub __all: std___cpp2rust_union_true__int__NV_,
    #[offset(72)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__int__NV_ {}
impl std_variant_int__NV_ {}
pub fn get_43(v: LvalueRef<std_variant_int__NV_>) -> LvalueRef<NV> {
    let v = v.as_pointer();
    if ({ std_variant_int__NV_::index(LvalueRef::bind((v).clone())) }) != (1_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_41(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct V {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<V_VTable>,
    #[offset(8)]
    pub v: i32,
}
pub struct V_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<V>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<V>),
    pub __destroy: fn(Ptr<V>),
    pub id: fn(LvalueRef<V>) -> i32,
}
impl V {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<V>(c"1V"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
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
        id: |__this| V::id(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn id_virtual(this: LvalueRef<V>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().id;
        __f(this)
    }
}
impl V {
    fn delete_virtual(__p: Ptr<V>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl V {
    fn destroy_virtual(this: LvalueRef<V>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl V {
    pub fn id(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 0;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<V>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&V::__VTABLE_0));
        field!(this, v).write(field!(_a0, v).read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&V::__VTABLE_0));
        field!(this, v).write(1);
    }
}
impl Destructible for V {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&V::__VTABLE_0));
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
#[byte_size(64)]
pub struct A {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<V>,
    #[offset(8)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<V>,
    #[offset(24)]
    pub a: i32,
}
impl A {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<A>(c"1A"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<V>::owner::<A>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<V>::owner::<A>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<V>::owner::<A>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        id: |__this| {
            A::id(LvalueRef::bind(VirtualBase::<V>::owner::<A>(
                &(__this.as_pointer()),
            )))
        },
    };
    pub fn id_virtual(this: LvalueRef<A>) -> i32 {
        V::id_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
        ))
    }
}
impl A {
    fn delete_virtual(__p: Ptr<A>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl A {
    fn destroy_virtual(this: LvalueRef<A>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl A {
    pub fn id(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 1;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<A>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<A>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            V::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(field!(_a0, __vbase_ptr).cloned()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&A::__VTABLE_0));
        field!(this, a).write(field!(_a0, a).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<A>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<A>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            V::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&A::__VTABLE_0));
        field!(this, a).write({ (*_a0.upgrade().deref()).a });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            V::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&A::__VTABLE_0));
        field!(this, a).write(2);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct B {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<V>,
    #[offset(8)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<V>,
    #[offset(24)]
    pub b: i32,
}
impl B {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<V>::owner::<B>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<V>::owner::<B>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<V>::owner::<B>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        id: |__this| {
            V::id(LvalueRef::bind(
                (VirtualBase::<V>::owner::<B>(&(__this.as_pointer())))
                    .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
            ))
        },
    };
}
impl B {
    fn delete_virtual(__p: Ptr<B>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl B {
    fn destroy_virtual(this: LvalueRef<B>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl B {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            V::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(field!(_a0, __vbase_ptr).cloned()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, b).write(field!(_a0, b).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<B>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            V::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, b).write({ (*_a0.upgrade().deref()).b });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            V::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, b).write(3);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(192)]
pub struct D {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<V>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<V>,
    #[offset(24)]
    #[byte_size(64)]
    pub __base: A,
    #[offset(88)]
    #[byte_size(64)]
    pub __base_1: B,
    #[offset(152)]
    pub d: i32,
}
impl D {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<V>::owner::<D>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<(A, D)>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<(A, B)>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<(B, D)>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<(B, A)>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<V>::owner::<D>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<V>::owner::<D>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        id: |__this| {
            D::id(LvalueRef::bind(VirtualBase::<V>::owner::<D>(
                &(__this.as_pointer()),
            )))
        },
    };
    pub fn id_virtual(this: LvalueRef<D>) -> i32 {
        V::id_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
        ))
    }
}
impl D {
    fn delete_virtual(__p: Ptr<D>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl D {
    fn destroy_virtual(this: LvalueRef<D>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl D {
    pub fn id(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 2;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<D>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            V::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(field!(_a0, __vbase_ptr).cloned()),
            );
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        A::constructor_2_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        B::constructor_2_base(
            field_ptr!(this, __base_1),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(this, d).write(field!(_a0, d).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<D>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            V::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        A::constructor_3_base(
            field_ptr!(this, __base),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        B::constructor_3_base(
            field_ptr!(this, __base_1),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(this, d).write({ (*_a0.upgrade().deref()).d });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            V::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        A::constructor_1_base(field_ptr!(this, __base), false);
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        B::constructor_1_base(field_ptr!(this, __base_1), false);
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(this, d).write(4);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Plain {
    #[offset(0)]
    pub p: i32,
}
impl Plain {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Plain {
    fn default() -> Self {
        { Plain { p: 7 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct NV {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Plain>,
    #[offset(8)]
    #[byte_size(4)]
    pub __vbase: VirtualBase<Plain>,
    #[offset(12)]
    pub n: i32,
}
impl NV {
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(<Plain>::default());
        }
        field!(this, n).write(8);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<NV>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<NV>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone()))
                .write(*field!(_a0, __vbase_ptr).cloned().upgrade().deref());
        }
        field!(this, n).write(field!(_a0, n).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<NV>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<NV>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(
                *{ (*_a0.upgrade().deref()).__vbase_ptr.clone() }
                    .upgrade()
                    .deref(),
            );
        }
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(304)]
pub struct Holds {
    #[offset(0)]
    pub c: i8,
    #[offset(8)]
    #[byte_size(192)]
    pub d: D,
    #[offset(200)]
    #[byte_size(96)]
    #[array_len(2)]
    pub nv: Box<[NV]>,
    #[offset(296)]
    pub e: i8,
}
impl Holds {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, c).write('x' as i8);
        D::constructor_1(field_ptr!(this, d));
        for __tmp_0 in 0..2 {
            NV::constructor_1(field_ptr!(this, nv).decay().offset(__tmp_0));
        }
        field!(this, e).write('y' as i8);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Holds>>) {
        let _a0 = _a0.const_cast();
        field!(this, c).write(field!(_a0, c).read());
        D::constructor_2(field_ptr!(this, d), LvalueRef::bind(field_ptr!(_a0, d)));
        for __tmp_1 in 0..2 {
            NV::constructor_2(
                field_ptr!(this, nv).decay().offset(__tmp_1),
                LvalueRef::bind(array_field_ptr!(_a0, nv).offset(__tmp_1)),
            );
        }
        field!(this, e).write(field!(_a0, e).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holds>) {
        let _a0 = _a0.as_pointer();
        field!(this, c).write({ (*_a0.upgrade().deref()).c });
        D::constructor_3(field_ptr!(this, d), RvalueRef::bind(field_ptr!(_a0, d)));
        for __tmp_2 in 0..2 {
            NV::constructor_3(
                field_ptr!(this, nv).decay().offset(__tmp_2),
                RvalueRef::bind(array_field_ptr!(_a0, nv).offset(__tmp_2)),
            );
        }
        field!(this, e).write({ (*_a0.upgrade().deref()).e });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(200)]
pub struct Buf_D_ {
    #[offset(0)]
    #[byte_size(192)]
    #[array_len(192)]
    pub mem: Box<[u8]>,
    #[offset(192)]
    pub guard: i32,
}
impl Buf_D_ {
    pub fn make(this: LvalueRef<Self>) -> Ptr<D> {
        let this = this.as_pointer();
        return {
            let __p = ((array_field_ptr!(this, mem)).to_any()).reinterpret_cast::<D>();
            D::constructor_1(__p.clone());
            __p
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Buf_D_ {
    fn default() -> Self {
        {
            Buf_D_ {
                mem: (0..192).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 77,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(312)]
pub struct Buf_Holds_ {
    #[offset(0)]
    #[byte_size(304)]
    #[array_len(304)]
    pub mem: Box<[u8]>,
    #[offset(304)]
    pub guard: i32,
}
impl Buf_Holds_ {
    pub fn make(this: LvalueRef<Self>) -> Ptr<Holds> {
        let this = this.as_pointer();
        return {
            let __p = ((array_field_ptr!(this, mem)).to_any()).reinterpret_cast::<Holds>();
            Holds::constructor_1(__p.clone());
            __p
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Buf_Holds_ {
    fn default() -> Self {
        {
            Buf_Holds_ {
                mem: (0..304).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 77,
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let b: Value<Buf_D_> = Rc::new(RefCell::new(<Buf_D_>::default()));
    let mut d: Ptr<D> = { Buf_D_::make(LvalueRef::bind(b.as_pointer())) };
    printf!(
        b"%d %d %d %d %d %d\n",
        field!(field!(d, __vbase_ptr).cloned(), v).read(),
        field!(field!(d, __base), a).read(),
        field!(field!(d, __base_1), b).read(),
        field!(d, d).read(),
        { D::id_virtual(LvalueRef::bind((d).clone()),) },
        { (*b.borrow()).guard }
    );
    let mut v: Ptr<V> = (d).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
    printf!(b"%d\n", { V::id_virtual(LvalueRef::bind((v).clone()),) });
    {
        V::destroy_virtual(LvalueRef::bind((v).clone()))
    };
    let h: Value<Buf_Holds_> = Rc::new(RefCell::new(<Buf_Holds_>::default()));
    let mut p: Ptr<Holds> = { Buf_Holds_::make(LvalueRef::bind(h.as_pointer())) };
    printf!(
        b"%c %d %d %d %c %d\n",
        field!(p, c).read() as i32,
        { (*field!(field!(p, d), __vbase_ptr).cloned().upgrade().deref()).v },
        field!(array_elem!(p, nv, 1), n).read(),
        field!(field!(array_elem!(p, nv, 1), __vbase_ptr).cloned(), p).read(),
        field!(p, e).read() as i32,
        { (*h.borrow()).guard }
    );
    Destructible::destroy(ReferenceBinding::bind_lvalue((p).clone()));
    object!(
        o,
        std_optional_D_::constructor_9_1(in_place_0.with(|rc| *rc.borrow()))
    );
    printf!(b"%d\n", {
        D::id_virtual(LvalueRef::bind({
            std_optional_D_::operator_arrow_23(LvalueRef::bind(o.as_pointer()))
        }))
    });
    object!(w, std_variant_int__NV_, |w| {
        temporary!(__tmp_3: Value<NV > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_int__NV_::constructor_4_1(
            w.clone(),
            RvalueRef::bind(temporary!(__tmp_3, NV::constructor_1(__tmp_3.as_pointer()))),
        )
    });
    printf!(b"%d\n", {
        (*field!(
            ({ get_43(LvalueRef::bind(w.as_pointer()),) }).as_pointer(),
            __vbase_ptr
        )
        .cloned()
        .upgrade()
        .deref())
        .p
    });
    object!(x, std_any, |x| {
        temporary!(__tmp_4: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_any::constructor_4_1(
            x.clone(),
            RvalueRef::bind(temporary!(__tmp_4, D::constructor_1(__tmp_4.as_pointer()))),
        )
    });
    printf!(b"%d\n", {
        D::id_virtual(LvalueRef::bind(
            ({ any_cast_6(LvalueRef::bind(x.as_pointer())) }).as_pointer(),
        ))
    });
    object!(mut many, CxxVector<D>, |many| CxxVector::construct(
        many,
        (3_usize,)
    ));
    {
        temporary!(__tmp_5: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut many,
            (temporary!(__tmp_5, D::constructor_1(__tmp_5.as_pointer()))).bind_rvalue(),
        )
    };
    printf!(
        b"%d %d\n",
        {
            (*field!((many).element(3_usize), __vbase_ptr)
                .cloned()
                .upgrade()
                .deref())
            .v
        },
        { D::id_virtual(LvalueRef::bind((many).element(2_usize)),) }
    );
    let arr: Value<Box<[D]>> = Rc::new(RefCell::new(
        (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    for __tmp_6 in 0..3 {
        D::constructor_1(arr.as_pointer().decay().offset(__tmp_6));
    }
    let _dtor_arr = DestroyGuard::new(&arr);
    printf!(
        b"%d\n",
        ((576usize as usize).wrapping_div(192usize as usize)) as i32
    );
    let mut raw_: AnyPtr = libcc2rs::c_malloc(48usize);
    let mut nv: Ptr<NV> = {
        let __p = (raw_).reinterpret_cast::<NV>();
        NV::constructor_1(__p.clone());
        __p
    };
    printf!(b"%d\n", field!(field!(nv, __vbase_ptr).cloned(), p).read());
    libcc2rs::c_free((raw_).clone());
    0
}
pub fn type_info_of_4(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_44> = (*first_45.with(Value::clone).borrow()).clone();
        'loop_: while !((node).is_null()) {
            'for_body: {
                if {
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
                } == 0
                {
                    return LvalueRef::bind(field_ptr!(node, info));
                }
            }
            node = field!(node, next).cloned();
        }
    }
    let __rhs = {
        let __p = Ptr::alloc(<Node_44 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_45.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_45.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_45.with(Value::clone).borrow(), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_44 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_44>,
}
thread_local!(
    static first_45: Value<Ptr<Node_44>> = Rc::new(RefCell::new(Ptr::<Node_44>::null()));
);
impl Constructor<()> for D {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        D::constructor_1(__return.clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for D {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        D::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl CopyAssignable for std_optional_D_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_D_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_D_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_D_::move_assign is never defined")
    }
}
impl CopyAssignable for std_variant_int__NV_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__NV_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_int__NV_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__NV_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = in_place_index_2.with(|_| ());
    let _ = value_3.with(|_| ());
    let _ = trivial__8.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_9.with(|_| ());
    let _ = variant_npos_15.with(|_| ());
    let _ = __trivial_16.with(|_| ());
    let _ = __copies_19.with(|_| ());
    let _ = __moves_22.with(|_| ());
    let _ = __copy_assigns_25.with(|_| ());
    let _ = __move_assigns_28.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_18.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_17.with(|_| ());
}
