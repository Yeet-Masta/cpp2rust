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
pub struct std_in_place_type_t_P_ {}
thread_local!(
    pub static in_place_type_1: Value<std_in_place_type_t_P_> =
        Rc::new(RefCell::new(<std_in_place_type_t_P_>::default()));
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
    pub static in_place_index_2: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
thread_local!(
    pub static in_place_index_3: Value<std_in_place_index_t_1_> =
        Rc::new(RefCell::new(<std_in_place_index_t_1_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___any_construct {}
thread_local!(
    pub static value_4: Value<i8> = Rc::new(RefCell::new(0_i8));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___any_tag_P_ {}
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
        P::constructor_1(field_ptr!(this, value), args_1.read(), args_2.read());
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
        field!(this, value).write(*args.upgrade().deref());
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
        tag: |__this| {
            std___any_holder_P_::tag(LvalueRef::bind(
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
    pub fn tag_virtual(this: LvalueRef<Const<std___any_holder_P_>>) -> Ptr<i8> {
        std___any_value::tag_virtual(LvalueRef::bind(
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
    pub fn tag(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return value_4.with(|v| v.as_pointer());
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_5(Ptr::<i8>::from_string_literal(b"1P")) }).const_cast(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_holder_P_>>) {
        let _a0 = _a0.const_cast();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_P_::__VTABLE_0));
        field!(this, value).write(field!(_a0, value).read());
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
        mut _a0: std_in_place_type_t_P_,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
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
            ({ type_info_of_5(Ptr::<i8>::from_string_literal(b"v")) }).const_cast()
        } else {
            ({ std___any_value::type__virtual(LvalueRef::bind(field!(this, value_).cloned())) })
                .const_cast()
        });
    }
    pub fn __get_17_struct_P(this: LvalueRef<Const<Self>>) -> Ptr<P> {
        let this = this.const_cast();
        {
            if (!((field!(this, value_).cloned()).is_null()))
                && ({
                    { std___any_value::tag_virtual(LvalueRef::bind(field!(this, value_).cloned())) }
                } == { value_4.with(|v| v.as_pointer()) })
            {
                return field_ptr!(
                    (field!(this, value_).cloned()).map_non_null(|__p| __p
                        .derived_ptr::<std___any_holder_P_>(offset_of_field!(
                            std___any_holder_P_,
                            __base
                        ))),
                    value
                );
            }
        }
        return Ptr::<P>::null();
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
pub fn make_any_6(__return: Ptr<std_any>, args_0: RvalueRef<i32>, args_1: RvalueRef<i32>) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    std_any::constructor_5_1(
        __return.clone(),
        in_place_type_1.with(|rc| *rc.borrow()),
        RvalueRef::bind((args_0).clone()),
        RvalueRef::bind((args_1).clone()),
    );
    return;
}
pub fn any_cast_7(mut any: Ptr<std_any>) -> Ptr<P> {
    return if (any).is_null() {
        Ptr::<P>::null()
    } else {
        { std_any::__get_17_struct_P(LvalueRef::bind((any).clone())) }
    };
}
pub fn any_cast_8(any: LvalueRef<std_any>) -> LvalueRef<P> {
    let any = any.as_pointer();
    let mut value: Ptr<P> = { any_cast_7((any).clone()) };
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
        mut _a0: std_in_place_t,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        std_cpp2rust_optional_storage_P__true_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
        );
    }
}
thread_local!(
    static trivial__10: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct std_optional_P_ {
    #[offset(0)]
    #[byte_size(12)]
    pub __base: std_cpp2rust_optional_storage_P__true_,
}
impl std_optional_P_ {
    pub fn operator_arrow_23(this: LvalueRef<Self>) -> Ptr<P> {
        let this = this.as_pointer();
        return (anon_9::value_(field_ptr!(field_ptr!(this, __base), anon_9))).clone();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_true_ {}
impl std_cpp2rust_optional_unusable_true_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_false_ {}
impl std_cpp2rust_optional_unusable_false_ {}
thread_local!(
    pub static cpp2rust_is_trivial_optional_11: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_t {}
impl std_cpp2rust_optional_storage_P__true_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        field!(this, anon_9).write(<anon_9 as ZeroInitialization>::zero_init());
        P::constructor_1(
            anon_9::value_(field_ptr!(this, anon_9)),
            args_1.read(),
            args_2.read(),
        );
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_9 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_9 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<P> {
        this.reinterpret_cast()
    }
}
impl Default for anon_9 {
    fn default() -> Self {
        <anon_9 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct std_cpp2rust_optional_storage_P__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub anon_9: anon_9,
    #[offset(8)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_P__true_ {}
impl std_optional_P_ {}
thread_local!(
    pub static variant_npos_17: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_variant_int__P_ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_type_t_P_,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        std___cpp2rust_variant_storage_true__int__P_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_3.with(|rc| *rc.borrow()),
            RvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
        );
    }
}
impl std_variant_int__P_ {
    pub fn constructor_7_2(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_1_,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        std___cpp2rust_variant_storage_true__int__P_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_3.with(|rc| *rc.borrow()),
            RvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
        );
    }
}
thread_local!(
    static __trivial_18: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copies_21: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_24: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_27: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_30: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct std_variant_int__P_ {
    #[offset(0)]
    #[byte_size(12)]
    pub __base: std___cpp2rust_variant_storage_true__int__P_,
}
impl std_variant_int__P_ {
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if { std_variant_int__P_::valueless_by_exception(LvalueRef::bind(this.clone())) } {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
}
thread_local!(
    pub static __cpp2rust_count_33: Value<usize> = Rc::new(RefCell::new(
        ((false as usize) as usize)
            .wrapping_add(((true as usize) as usize).wrapping_add(0_usize) as usize),
    ));
);
pub fn __cpp2rust_index_among_36() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_37() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_37() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_unusable {}
impl std___cpp2rust_unusable {}
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_20: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_19: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
impl std___cpp2rust_union_true__int__P_ {
    pub fn construct_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_1_,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        this.write(<std___cpp2rust_union_true__int__P_ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_true__P_::construct_1(
            std___cpp2rust_union_true__int__P_::rest(this.clone()),
            in_place_index_2.with(|rc| *rc.borrow()),
            RvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true__int__P_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__int__P_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true__P_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__int__P_ {}
impl std___cpp2rust_union_true__P_ {
    pub fn construct_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_0_,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        this.write(<std___cpp2rust_union_true__P_ as ZeroInitialization>::zero_init());
        P::constructor_1(
            std___cpp2rust_union_true__P_::first(this.clone()),
            args_1.read(),
            args_2.read(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true__P_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__P_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<P> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__P_ {}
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
pub fn __cpp2rust_alternative_43(
    all: LvalueRef<std___cpp2rust_union_true__int__P_>,
) -> LvalueRef<P> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_44(LvalueRef::bind(
                    (std___cpp2rust_union_true__int__P_::rest(all.clone())).clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_44(all: LvalueRef<std___cpp2rust_union_true__P_>) -> LvalueRef<P> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind((std___cpp2rust_union_true__P_::first(all.clone())).clone());
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_true__int__P_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_1_,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        std___cpp2rust_union_true__int__P_::construct_1(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
        );
        field!(this, __index).write(1_u64 as u8);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct std___cpp2rust_variant_storage_true__int__P_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __all: std___cpp2rust_union_true__int__P_,
    #[offset(8)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__int__P_ {}
impl std_variant_int__P_ {}
impl std_variant_int__P_ {}
pub fn get_45(v: LvalueRef<std_variant_int__P_>) -> LvalueRef<P> {
    let v = v.as_pointer();
    if ({ std_variant_int__P_::index(LvalueRef::bind((v).clone())) }) != (1_u64 as usize) {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_43(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_46(v: LvalueRef<std_variant_int__P_>) -> LvalueRef<P> {
    let v = v.as_pointer();
    return LvalueRef::bind(({ get_45(LvalueRef::bind((v).clone())) }).as_pointer());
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
    object!(o, std_optional_P_, |o| {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_optional_P_::constructor_9_1(
            o.clone(),
            in_place_0.with(|rc| *rc.borrow()),
            RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(1)))),
            RvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(2)))),
        )
    });
    object!(v, std_variant_int__P_, |v| {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_int__P_::constructor_5_1(
            v.clone(),
            in_place_type_1.with(|rc| *rc.borrow()),
            RvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(3)))),
            RvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(4)))),
        )
    });
    object!(w, std_variant_int__P_, |w| {
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_int__P_::constructor_7_2(
            w.clone(),
            in_place_index_3.with(|rc| *rc.borrow()),
            RvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(5)))),
            RvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(6)))),
        )
    });
    object!(a, std_any, |a| {
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_any::constructor_5_1(
            a.clone(),
            in_place_type_1.with(|rc| *rc.borrow()),
            RvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(7)))),
            RvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(8)))),
        )
    });
    object!(b, std_any, |b| {
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_8 = Rc::new(RefCell::new(9)));
            temporary!(__tmp_9 = Rc::new(RefCell::new(10)));
            make_any_6(
                b.clone(),
                RvalueRef::bind(__tmp_8.as_pointer()),
                RvalueRef::bind(__tmp_9.as_pointer()),
            )
        }
    });
    printf!(
        b"%d %d %d %d %d\n",
        field!(
            { std_optional_P_::operator_arrow_23(LvalueRef::bind(o.as_pointer()),) },
            x
        )
        .read(),
        field!(
            ({ get_46(LvalueRef::bind(v.as_pointer()),) }).as_pointer(),
            y
        )
        .read(),
        field!(
            ({ get_45(LvalueRef::bind(w.as_pointer()),) }).as_pointer(),
            x
        )
        .read(),
        field!(
            ({ any_cast_8(LvalueRef::bind(a.as_pointer()),) }).as_pointer(),
            y
        )
        .read(),
        field!({ any_cast_7(b.as_pointer(),) }, x).read()
    );
    0
}
pub fn type_info_of_5(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_47> = (*first_48.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_47 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_48.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_48.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_48.with(Value::clone).borrow(), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_47 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_47>,
}
thread_local!(
    static first_48: Value<Ptr<Node_47>> = Rc::new(RefCell::new(Ptr::<Node_47>::null()));
);
pub fn __cpp2rust_init_globals() {
    let _ = in_place_0.with(|_| ());
    let _ = in_place_type_1.with(|_| ());
    let _ = in_place_index_2.with(|_| ());
    let _ = in_place_index_3.with(|_| ());
    let _ = value_4.with(|_| ());
    let _ = trivial__10.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_11.with(|_| ());
    let _ = variant_npos_17.with(|_| ());
    let _ = __trivial_18.with(|_| ());
    let _ = __copies_21.with(|_| ());
    let _ = __moves_24.with(|_| ());
    let _ = __copy_assigns_27.with(|_| ());
    let _ = __move_assigns_30.with(|_| ());
    let _ = __cpp2rust_count_33.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_20.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_19.with(|_| ());
}
