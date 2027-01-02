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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_exception {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_exception>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_exception>),
    pub __destroy: fn(Ptr<std_exception>),
    pub what: fn(LvalueRef<Const<std_exception>>) -> Ptr<i8>,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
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
        what: |__this| std_exception::what(LvalueRef::bind(__this.const_cast())),
    };
    pub fn what_virtual(this: LvalueRef<Const<std_exception>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().what;
        __f(this)
    }
}
impl std_exception {
    fn delete_virtual(__p: Ptr<std_exception>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_exception {
    fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::exception");
    }
}
impl Destructible for std_exception {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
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
    pub fn operator_ne(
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
        }) != 0;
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_typeid {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_typeid {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_typeid>(c"St10bad_typeid"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_typeid>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_typeid::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_typeid>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_typeid {
    fn delete_virtual(__p: Ptr<std_bad_typeid>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_typeid {
    fn destroy_virtual(this: LvalueRef<std_bad_typeid>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_typeid {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_typeid");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_typeid>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_typeid>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_type_t_ThrowOnCopy_ {}
thread_local!(
    pub static in_place_type_0: Value<std_in_place_type_t_ThrowOnCopy_> =
        Rc::new(RefCell::new(<std_in_place_type_t_ThrowOnCopy_>::default()));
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
pub struct std___any_tag_ThrowOnCopy_ {}
thread_local!(
    pub static value_4: Value<i8> = Rc::new(RefCell::new(0_i8));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___any_tag_X_ {}
thread_local!(
    pub static value_5: Value<i8> = Rc::new(RefCell::new(0_i8));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___any_tag_ThrowOnCopy__2 {}
thread_local!(
    pub static value_6: Value<i8> = Rc::new(RefCell::new(0_i8));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___any_tag_ThrowOnCopy__3 {}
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
impl std___any_holder_ThrowOnCopy_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: LvalueRef<ThrowOnCopy_7>,
    ) {
        let args = args.as_pointer();
        std___any_value::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy_::__VTABLE_0));
        ThrowOnCopy_7::constructor_2(field_ptr!(this, value), LvalueRef::bind((args).clone()));
    }
}
impl std___any_holder_ThrowOnCopy_ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<ThrowOnCopy_7>>,
    ) {
        let args = args.const_cast();
        std___any_value::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy_::__VTABLE_0));
        ThrowOnCopy_7::constructor_2(field_ptr!(this, value), LvalueRef::bind((args).clone()));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___any_holder_ThrowOnCopy_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___any_value,
    #[offset(8)]
    #[byte_size(1)]
    pub value: ThrowOnCopy_7,
}
impl std___any_holder_ThrowOnCopy_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {__type: TypeInfo::of::<std___any_holder_ThrowOnCopy_>(c"St12__any_holderIZ3badISt3anySt7variantIJiS1_St10shared_ptrIiESt8functionIFivEEEEEbRT0_E11ThrowOnCopyE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___any_holder_ThrowOnCopy_>(offset_of_field!(std___any_holder_ThrowOnCopy_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___any_holder_ThrowOnCopy_>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___any_holder_ThrowOnCopy_>(offset_of_field!(std___any_holder_ThrowOnCopy_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___any_holder_ThrowOnCopy_>(offset_of_field!(std___any_holder_ThrowOnCopy_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },clone: |__this, |  { std___any_holder_ThrowOnCopy_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___any_holder_ThrowOnCopy_>(offset_of_field!(std___any_holder_ThrowOnCopy_, __base))), ) },tag: |__this, |  { std___any_holder_ThrowOnCopy_::tag(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___any_holder_ThrowOnCopy_>(offset_of_field!(std___any_holder_ThrowOnCopy_, __base))), ) },type_: |__this, |  { std___any_holder_ThrowOnCopy_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___any_holder_ThrowOnCopy_>(offset_of_field!(std___any_holder_ThrowOnCopy_, __base))), ) },};
    pub fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_ThrowOnCopy_>>,
    ) -> Ptr<std___any_value> {
        std___any_value::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn tag_virtual(this: LvalueRef<Const<std___any_holder_ThrowOnCopy_>>) -> Ptr<i8> {
        std___any_value::tag_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_holder_ThrowOnCopy_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___any_holder_ThrowOnCopy_ {
    fn delete_virtual(__p: Ptr<std___any_holder_ThrowOnCopy_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___any_holder_ThrowOnCopy_ {
    fn destroy_virtual(this: LvalueRef<std___any_holder_ThrowOnCopy_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_ThrowOnCopy_ {
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___any_value> {
        let this = this.const_cast();
        return ({
            let __p =
                Ptr::alloc(<std___any_holder_ThrowOnCopy_ as ZeroInitialization>::zero_init());
            std___any_holder_ThrowOnCopy_::constructor_1_2(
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
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef ::bind ( (  { type_info_of_8 ( Ptr::<i8 >::from_string_literal(b"Z3badISt3anySt7variantIJiS0_St10shared_ptrIiESt8functionIFivEEEEEbRT0_E11ThrowOnCopy" ) , ) }   ).const_cast() ) ;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_holder_ThrowOnCopy_>>) {
        let _a0 = _a0.const_cast();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy_::__VTABLE_0));
        ThrowOnCopy_7::constructor_2(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___any_holder_ThrowOnCopy_>) {
        let _a0 = _a0.as_pointer();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy_::__VTABLE_0));
        ThrowOnCopy_7::constructor_2(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
}
impl std___any_holder_X_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: std___any_construct, args: RvalueRef<X_9>) {
        let args = args.as_pointer();
        std___any_value::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_X_::__VTABLE_0));
        field!(this, value).write(*args.upgrade().deref());
    }
}
impl std___any_holder_X_ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<X_9>>,
    ) {
        let args = args.const_cast();
        std___any_value::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_X_::__VTABLE_0));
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
pub struct std___any_holder_X_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___any_value,
    #[offset(8)]
    #[byte_size(1)]
    pub value: X_9,
}
impl std___any_holder_X_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {__type: TypeInfo::of::<std___any_holder_X_>(c"St12__any_holderIZ3badISt3anySt7variantIJiS1_St10shared_ptrIiESt8functionIFivEEEEEbRT0_E1XE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___any_holder_X_>(offset_of_field!(std___any_holder_X_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___any_holder_X_>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___any_holder_X_>(offset_of_field!(std___any_holder_X_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___any_holder_X_>(offset_of_field!(std___any_holder_X_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },clone: |__this, |  { std___any_holder_X_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___any_holder_X_>(offset_of_field!(std___any_holder_X_, __base))), ) },tag: |__this, |  { std___any_holder_X_::tag(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___any_holder_X_>(offset_of_field!(std___any_holder_X_, __base))), ) },type_: |__this, |  { std___any_holder_X_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___any_holder_X_>(offset_of_field!(std___any_holder_X_, __base))), ) },};
    pub fn clone_virtual(this: LvalueRef<Const<std___any_holder_X_>>) -> Ptr<std___any_value> {
        std___any_value::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn tag_virtual(this: LvalueRef<Const<std___any_holder_X_>>) -> Ptr<i8> {
        std___any_value::tag_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_holder_X_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___any_holder_X_ {
    fn delete_virtual(__p: Ptr<std___any_holder_X_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___any_holder_X_ {
    fn destroy_virtual(this: LvalueRef<std___any_holder_X_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_X_ {
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___any_value> {
        let this = this.const_cast();
        return ({
            let __p = Ptr::alloc(<std___any_holder_X_ as ZeroInitialization>::zero_init());
            std___any_holder_X_::constructor_1_2(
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
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                type_info_of_8(Ptr::<i8>::from_string_literal(
                    b"Z3badISt3anySt7variantIJiS0_St10shared_ptrIiESt8functionIFivEEEEEbRT0_E1X",
                ))
            })
            .const_cast(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_holder_X_>>) {
        let _a0 = _a0.const_cast();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_X_::__VTABLE_0));
        field!(this, value).write(field!(_a0, value).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___any_holder_X_>) {
        let _a0 = _a0.as_pointer();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_X_::__VTABLE_0));
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
    }
}
impl std___any_holder_ThrowOnCopy__2 {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: LvalueRef<ThrowOnCopy_10>,
    ) {
        let args = args.as_pointer();
        std___any_value::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy__2::__VTABLE_0));
        ThrowOnCopy_10::constructor_2(field_ptr!(this, value), LvalueRef::bind((args).clone()));
    }
}
impl std___any_holder_ThrowOnCopy__2 {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<ThrowOnCopy_10>>,
    ) {
        let args = args.const_cast();
        std___any_value::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy__2::__VTABLE_0));
        ThrowOnCopy_10::constructor_2(field_ptr!(this, value), LvalueRef::bind((args).clone()));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___any_holder_ThrowOnCopy__2 {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___any_value,
    #[offset(8)]
    #[byte_size(1)]
    pub value: ThrowOnCopy_10,
}
impl std___any_holder_ThrowOnCopy__2 {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {__type: TypeInfo::of::<std___any_holder_ThrowOnCopy__2>(c"St12__any_holderIZ3badISt10shared_ptrIiESt7variantIJiSt3anyS2_St8functionIFivEEEEEbRT0_E11ThrowOnCopyE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___any_holder_ThrowOnCopy__2>(offset_of_field!(std___any_holder_ThrowOnCopy__2, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___any_holder_ThrowOnCopy__2>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___any_holder_ThrowOnCopy__2>(offset_of_field!(std___any_holder_ThrowOnCopy__2, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___any_holder_ThrowOnCopy__2>(offset_of_field!(std___any_holder_ThrowOnCopy__2, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },clone: |__this, |  { std___any_holder_ThrowOnCopy__2::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___any_holder_ThrowOnCopy__2>(offset_of_field!(std___any_holder_ThrowOnCopy__2, __base))), ) },tag: |__this, |  { std___any_holder_ThrowOnCopy__2::tag(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___any_holder_ThrowOnCopy__2>(offset_of_field!(std___any_holder_ThrowOnCopy__2, __base))), ) },type_: |__this, |  { std___any_holder_ThrowOnCopy__2::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___any_holder_ThrowOnCopy__2>(offset_of_field!(std___any_holder_ThrowOnCopy__2, __base))), ) },};
    pub fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_ThrowOnCopy__2>>,
    ) -> Ptr<std___any_value> {
        std___any_value::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn tag_virtual(this: LvalueRef<Const<std___any_holder_ThrowOnCopy__2>>) -> Ptr<i8> {
        std___any_value::tag_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_holder_ThrowOnCopy__2>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___any_holder_ThrowOnCopy__2 {
    fn delete_virtual(__p: Ptr<std___any_holder_ThrowOnCopy__2>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___any_holder_ThrowOnCopy__2 {
    fn destroy_virtual(this: LvalueRef<std___any_holder_ThrowOnCopy__2>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_ThrowOnCopy__2 {
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___any_value> {
        let this = this.const_cast();
        return ({
            let __p =
                Ptr::alloc(<std___any_holder_ThrowOnCopy__2 as ZeroInitialization>::zero_init());
            std___any_holder_ThrowOnCopy__2::constructor_1_2(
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
        return value_5.with(|v| v.as_pointer());
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef ::bind ( (  { type_info_of_8 ( Ptr::<i8 >::from_string_literal(b"Z3badISt10shared_ptrIiESt7variantIJiSt3anyS1_St8functionIFivEEEEEbRT0_E11ThrowOnCopy" ) , ) }   ).const_cast() ) ;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_holder_ThrowOnCopy__2>>) {
        let _a0 = _a0.const_cast();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy__2::__VTABLE_0));
        ThrowOnCopy_10::constructor_2(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___any_holder_ThrowOnCopy__2>) {
        let _a0 = _a0.as_pointer();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy__2::__VTABLE_0));
        ThrowOnCopy_10::constructor_2(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
}
impl std___any_holder_ThrowOnCopy__3 {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: LvalueRef<ThrowOnCopy_11>,
    ) {
        let args = args.as_pointer();
        std___any_value::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy__3::__VTABLE_0));
        ThrowOnCopy_11::constructor_2(field_ptr!(this, value), LvalueRef::bind((args).clone()));
    }
}
impl std___any_holder_ThrowOnCopy__3 {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<ThrowOnCopy_11>>,
    ) {
        let args = args.const_cast();
        std___any_value::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy__3::__VTABLE_0));
        ThrowOnCopy_11::constructor_2(field_ptr!(this, value), LvalueRef::bind((args).clone()));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___any_holder_ThrowOnCopy__3 {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___any_value,
    #[offset(8)]
    #[byte_size(1)]
    pub value: ThrowOnCopy_11,
}
impl std___any_holder_ThrowOnCopy__3 {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {__type: TypeInfo::of::<std___any_holder_ThrowOnCopy__3>(c"St12__any_holderIZ3badISt8functionIFivEESt7variantIJiSt3anySt10shared_ptrIiES3_EEEbRT0_E11ThrowOnCopyE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___any_holder_ThrowOnCopy__3>(offset_of_field!(std___any_holder_ThrowOnCopy__3, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___any_holder_ThrowOnCopy__3>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___any_holder_ThrowOnCopy__3>(offset_of_field!(std___any_holder_ThrowOnCopy__3, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___any_holder_ThrowOnCopy__3>(offset_of_field!(std___any_holder_ThrowOnCopy__3, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },clone: |__this, |  { std___any_holder_ThrowOnCopy__3::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___any_holder_ThrowOnCopy__3>(offset_of_field!(std___any_holder_ThrowOnCopy__3, __base))), ) },tag: |__this, |  { std___any_holder_ThrowOnCopy__3::tag(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___any_holder_ThrowOnCopy__3>(offset_of_field!(std___any_holder_ThrowOnCopy__3, __base))), ) },type_: |__this, |  { std___any_holder_ThrowOnCopy__3::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___any_holder_ThrowOnCopy__3>(offset_of_field!(std___any_holder_ThrowOnCopy__3, __base))), ) },};
    pub fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_ThrowOnCopy__3>>,
    ) -> Ptr<std___any_value> {
        std___any_value::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn tag_virtual(this: LvalueRef<Const<std___any_holder_ThrowOnCopy__3>>) -> Ptr<i8> {
        std___any_value::tag_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_holder_ThrowOnCopy__3>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___any_holder_ThrowOnCopy__3 {
    fn delete_virtual(__p: Ptr<std___any_holder_ThrowOnCopy__3>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___any_holder_ThrowOnCopy__3 {
    fn destroy_virtual(this: LvalueRef<std___any_holder_ThrowOnCopy__3>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_ThrowOnCopy__3 {
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___any_value> {
        let this = this.const_cast();
        return ({
            let __p =
                Ptr::alloc(<std___any_holder_ThrowOnCopy__3 as ZeroInitialization>::zero_init());
            std___any_holder_ThrowOnCopy__3::constructor_1_2(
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
        return value_6.with(|v| v.as_pointer());
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef ::bind ( (  { type_info_of_8 ( Ptr::<i8 >::from_string_literal(b"Z3badISt8functionIFivEESt7variantIJiSt3anySt10shared_ptrIiES2_EEEbRT0_E11ThrowOnCopy" ) , ) }   ).const_cast() ) ;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_holder_ThrowOnCopy__3>>) {
        let _a0 = _a0.const_cast();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy__3::__VTABLE_0));
        ThrowOnCopy_11::constructor_2(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___any_holder_ThrowOnCopy__3>) {
        let _a0 = _a0.as_pointer();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_ThrowOnCopy__3::__VTABLE_0));
        ThrowOnCopy_11::constructor_2(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
}
impl std_any {
    pub fn constructor_4_1(this: Ptr<Self>, value: LvalueRef<ThrowOnCopy_7>) {
        let value = value.as_pointer();
        field!(this, value_).write(
            ({
                let __p =
                    Ptr::alloc(<std___any_holder_ThrowOnCopy_ as ZeroInitialization>::zero_init());
                std___any_holder_ThrowOnCopy_::constructor_1_1(
                    __p.clone(),
                    <std___any_construct>::default(),
                    LvalueRef::bind((value).clone()),
                );
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
        );
    }
}
impl std_any {
    pub fn constructor_4_2(this: Ptr<Self>, value: RvalueRef<X_9>) {
        let value = value.as_pointer();
        field!(this, value_).write(
            ({
                let __p = Ptr::alloc(<std___any_holder_X_ as ZeroInitialization>::zero_init());
                std___any_holder_X_::constructor_1_1(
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
impl std_any {
    pub fn constructor_4_3(this: Ptr<Self>, value: LvalueRef<ThrowOnCopy_10>) {
        let value = value.as_pointer();
        field!(this, value_).write(
            ({
                let __p = Ptr::alloc(
                    <std___any_holder_ThrowOnCopy__2 as ZeroInitialization>::zero_init(),
                );
                std___any_holder_ThrowOnCopy__2::constructor_1_1(
                    __p.clone(),
                    <std___any_construct>::default(),
                    LvalueRef::bind((value).clone()),
                );
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
        );
    }
}
impl std_any {
    pub fn constructor_4_4(this: Ptr<Self>, value: LvalueRef<ThrowOnCopy_11>) {
        let value = value.as_pointer();
        field!(this, value_).write(
            ({
                let __p = Ptr::alloc(
                    <std___any_holder_ThrowOnCopy__3 as ZeroInitialization>::zero_init(),
                );
                std___any_holder_ThrowOnCopy__3::constructor_1_1(
                    __p.clone(),
                    <std___any_construct>::default(),
                    LvalueRef::bind((value).clone()),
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
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef::bind(if (field!(this, value_).cloned()).is_null() {
            ({ type_info_of_8(Ptr::<i8>::from_string_literal(b"v")) }).const_cast()
        } else {
            ({ std___any_value::type__virtual(LvalueRef::bind(field!(this, value_).cloned())) })
                .const_cast()
        });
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
impl std_function_int____ {
    pub fn constructor_5_1(this: Ptr<Self>, f: FnPtr<fn() -> i32>) {
        field!(this, callable_)
            .write({ std_function_int____::make_17_int__ref__void_((f).clone()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_int____ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_int_>,
}
impl std_function_int____ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<std_function_int____>>) {
        let other = other.const_cast();
        field!(this, callable_).write(Ptr::<std___cpp2rust_callable_base_int_>::null());
        if !((field!(other, callable_).cloned()).is_null()) {
            let __rhs = {
                std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(
                    field!(other, callable_).cloned(),
                ))
            };
            field!(this, callable_).write(__rhs);
        }
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_function_int____>) {
        let other = other.as_pointer();
        field!(this, callable_).write(field!(other, callable_).cloned());
        field!(other, callable_).write(Ptr::<std___cpp2rust_callable_base_int_>::null());
    }
    pub fn target_15_void(this: LvalueRef<Self>) -> AnyPtr {
        let this = this.as_pointer();
        {}
        return AnyPtr::default();
    }
    pub fn target_15_int__void_(this: LvalueRef<Self>) -> FnPtr<fn() -> i32> {
        let this = this.as_pointer();
        {}
        return FnPtr::<fn() -> i32>::null();
    }
    pub fn target_15_int__ptr__void_(this: LvalueRef<Self>) -> Ptr<FnPtr<fn() -> i32>> {
        let this = this.as_pointer();
        {
            {
                let mut found: Ptr<std___cpp2rust_callable_int__ptr_____int_> = {
                    let __p = field!(this, callable_).cloned();
                    if __p.is_null() {
                        Ptr::<std___cpp2rust_callable_int__ptr_____int_>::null()
                    } else {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__cast;
                        __f(
                            __p.clone(),
                            ::std::any::TypeId::of::<std___cpp2rust_callable_int__ptr_____int_>(),
                        )
                        .map_or(
                            Ptr::<std___cpp2rust_callable_int__ptr_____int_>::null(),
                            |__r| *__r.downcast().unwrap(),
                        )
                    }
                };
                if !(found).is_null() {
                    return {
                        std___cpp2rust_callable_int__ptr_____int_::object(LvalueRef::bind(found))
                    };
                }
            }
        }
        return Ptr::<FnPtr<fn() -> i32>>::null();
    }
    fn make_17_int__ref__void_(f: FnPtr<fn() -> i32>) -> Ptr<std___cpp2rust_callable_base_int_> {
        {}
        return {
            temporary!(__tmp_0: Value<FnPtr<fn() -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let __p = Ptr::alloc(
                    <std___cpp2rust_callable_int__ptr_____int_ as ZeroInitialization>::zero_init(),
                );
                std___cpp2rust_callable_int__ptr_____int_::constructor_2(
                    __p.clone(),
                    RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new((f).clone())))),
                );
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base))
        };
    }
}
impl Destructible for std_function_int____ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, callable_).cloned();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
impl CopyAssignable for std_function_int____ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_function_int____>>,
    ) -> LvalueRef<std_function_int____> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            let mut callable: Ptr<std___cpp2rust_callable_base_int_> =
                if (field!(other, callable_).cloned()).is_null() {
                    Ptr::<std___cpp2rust_callable_base_int_>::null()
                } else {
                    {
                        std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(
                            field!(other, callable_).cloned(),
                        ))
                    }
                };
            {
                let __p = field!(this, callable_).cloned();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
            field!(this, callable_).write((callable).clone());
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_function_int____ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_function_int____>,
    ) -> LvalueRef<std_function_int____> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                let __p = field!(this, callable_).cloned();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
            field!(this, callable_).write(field!(other, callable_).cloned());
            field!(other, callable_).write(Ptr::<std___cpp2rust_callable_base_int_>::null());
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_function_int____ {
    fn default() -> Self {
        {
            std_function_int____ {
                callable_: Ptr::<std___cpp2rust_callable_base_int_>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_int_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_int_>) -> i32,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int_>,
    pub type_:
        fn(LvalueRef<Const<std___cpp2rust_callable_base_int_>>) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable =
        std___cpp2rust_callable_base_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int_>(
                c"St24__cpp2rust_callable_baseIiJEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_int_>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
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
pub struct std___cpp2rust_callable_int__ptr_____int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int_,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn() -> i32>,
}
impl std___cpp2rust_callable_int__ptr_____int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable =
        std___cpp2rust_callable_base_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_int__ptr_____int_>(
                c"St19__cpp2rust_callableIPFivEiJEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_int__ptr_____int_>(
                    offset_of_field!(std___cpp2rust_callable_int__ptr_____int_, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_int__ptr_____int_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_int__ptr_____int_>(
                    offset_of_field!(std___cpp2rust_callable_int__ptr_____int_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_int__ptr_____int_>(
                    offset_of_field!(std___cpp2rust_callable_int__ptr_____int_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this| {
                std___cpp2rust_callable_int__ptr_____int_::call(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_int__ptr_____int_>(
                        offset_of_field!(std___cpp2rust_callable_int__ptr_____int_, __base),
                    ),
                ))
            },
            clone: |__this| {
                std___cpp2rust_callable_int__ptr_____int_::clone(LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_callable_int__ptr_____int_>(
                        offset_of_field!(std___cpp2rust_callable_int__ptr_____int_, __base),
                    ),
                ))
            },
            type_: |__this| {
                std___cpp2rust_callable_int__ptr_____int_::type_(LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_callable_int__ptr_____int_>(
                        offset_of_field!(std___cpp2rust_callable_int__ptr_____int_, __base),
                    ),
                ))
            },
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_int__ptr_____int_>) -> i32 {
        std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__ptr_____int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int_> {
        std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__ptr_____int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_callable_int__ptr_____int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_int__ptr_____int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr_____int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_int__ptr_____int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr_____int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn() -> i32>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr_____int_::__VTABLE_0,
        ));
        field!(this, f_).write(f.read());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn() -> i32>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr_____int_::__VTABLE_0,
        ));
        field!(this, f_).write(f.read());
    }
    pub fn call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        {
            return { field!(this, f_).cloned().call() };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int_> {
        let this = this.const_cast();
        return ({
            let __p = Ptr::alloc(
                <std___cpp2rust_callable_int__ptr_____int_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_callable_int__ptr_____int_::constructor_1(
                __p.clone(),
                LvalueRef::bind(field_ptr!(this, f_)),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_8(Ptr::<i8>::from_string_literal(b"PFivE")) }).const_cast(),
        );
    }
    pub fn object(this: LvalueRef<Self>) -> Ptr<FnPtr<fn() -> i32>> {
        let this = this.as_pointer();
        return field_ptr!(this, f_);
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_int__ptr_____int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr_____int_::__VTABLE_0,
        ));
        field!(this, f_).write(field!(_a0, f_).cloned());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable_int__ptr_____int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr_____int_::__VTABLE_0,
        ));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_9(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_int_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_11(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_int_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<i32>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_int_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, pointer_)).bind_lvalue(),
            (field_ptr!(other, pointer_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, block_)).bind_lvalue(),
            (field_ptr!(other, block_)).bind_lvalue(),
        );
    }
}
impl Destructible for std_shared_ptr_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_int_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_1: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_1,
                        std_shared_ptr_int_::constructor_9(
                            __tmp_1.as_pointer(),
                            LvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_shared_ptr_int_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_int_>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_2: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_2,
                        std_shared_ptr_int_::constructor_11(
                            __tmp_2.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_int_ {
    fn default() -> Self {
        {
            std_shared_ptr_int_ {
                pointer_: Ptr::<i32>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct std___control_block {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___control_block_VTable>,
    #[offset(8)]
    pub uses: i64,
    #[offset(16)]
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___control_block>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___control_block>),
    pub __destroy: fn(Ptr<std___control_block>),
    pub dispose: fn(LvalueRef<std___control_block>),
    pub deleter: fn(LvalueRef<std___control_block>, LvalueRef<Const<std_type_info>>) -> AnyPtr,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().dispose;
        __f(this)
    }
    pub fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> AnyPtr {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().deleter;
        __f(this, __a0)
    }
}
impl std___control_block {
    fn delete_virtual(__p: Ptr<std___control_block>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        field!(this, uses).write(1_i64);
        field!(this, weak_uses).write(1_i64);
    }
    pub fn deleter(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_type_info>>) -> AnyPtr {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        return AnyPtr::default();
    }
    pub fn acquire(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            {
                let __p = field_ptr!(block, uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub fn acquire_used(mut block: Ptr<std___control_block>) -> bool {
        if (block).is_null() {
            return false;
        }
        let uses: Value<i64> = Rc::new(RefCell::new(::libcc2rs::atomic_load(field_ptr!(
            block, uses
        ))));
        'loop_: while (*uses.borrow()) != 0_i64 {
            if ::libcc2rs::atomic_compare_exchange(
                field_ptr!(block, uses),
                uses.as_pointer(),
                { (*uses.borrow()) + 1_i64 },
                |__a, __b| __a == __b,
            ) {
                return true;
            }
        }
        return false;
    }
    pub fn release(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            if {
                let __p = field_ptr!(block, uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_sub(__a)).1
            } == 0_i64
            {
                {
                    std___control_block::dispose_virtual(LvalueRef::bind((block).clone()))
                };
                {
                    std___control_block::release_weak((block).clone())
                };
            }
        }
    }
    pub fn acquire_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            {
                let __p = field_ptr!(block, weak_uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub fn release_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            if {
                let __p = field_ptr!(block, weak_uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_sub(__a)).1
            } == 0_i64
            {
                {
                    let __p = (block).clone();
                    if !__p.is_null() {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        field!(this, uses).write(field!(_a0, uses).read());
        field!(this, weak_uses).write(field!(_a0, weak_uses).read());
    }
}
impl Destructible for std___control_block {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn __cpp2rust_construct_12(object: LvalueRef<std_any>, args: RvalueRef<std_any>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<std_any>();
        std_any::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn __cpp2rust_construct_13(
    object: LvalueRef<std_shared_ptr_int_>,
    args: RvalueRef<std_shared_ptr_int_>,
) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<std_shared_ptr_int_>();
        std_shared_ptr_int_::constructor_11(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn __cpp2rust_construct_14(
    object: LvalueRef<std_function_int____>,
    args: RvalueRef<std_function_int____>,
) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<std_function_int____>();
        std_function_int____::constructor_4(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn __cpp2rust_construct_15(object: LvalueRef<ThrowOnCopy_16>, args: RvalueRef<ThrowOnCopy_16>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<ThrowOnCopy_16>();
        ThrowOnCopy_16::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn __cpp2rust_construct_17(object: LvalueRef<i32>, args: LvalueRef<Const<i32>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_variant_access {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_variant_access {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_variant_access>(c"St18bad_variant_access"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_variant_access>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_variant_access::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                    std_bad_variant_access,
                    __base
                )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_variant_access>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_variant_access {
    fn delete_virtual(__p: Ptr<std_bad_variant_access>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_variant_access {
    fn destroy_virtual(this: LvalueRef<std_bad_variant_access>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_variant_access {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::get: wrong index for variant");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_variant_access>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_variant_access>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
}
thread_local!(
    pub static variant_npos_18: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_variant_int__std_any__std_shared_ptr_int___std_function_int_____ {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::constructor_2_1(field_ptr!(this, __base), in_place_index_1 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static __trivial_19: Value<bool> =
        Rc::new(RefCell::new((true) && ((false) && ((false) && (false)))));
);
thread_local!(
    static __copies_24: Value<bool> =
        Rc::new(RefCell::new((true) && ((true) && ((true) && (true)))));
);
thread_local!(
    static __moves_29: Value<bool> =
        Rc::new(RefCell::new((true) && ((true) && ((true) && (true)))));
);
thread_local!(
    static __copy_assigns_34: Value<bool> = Rc::new(RefCell::new(
        (true) && ((true) && ((true) && ((true) && (true)))),
    ));
);
thread_local!(
    static __move_assigns_39: Value<bool> = Rc::new(RefCell::new(
        (true) && ((true) && ((true) && ((true) && (true)))),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_variant_int__std_any__std_shared_ptr_int___std_function_int_____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____ , }
impl std_variant_int__std_any__std_shared_ptr_int___std_function_int_____ {
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if {
            std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::valueless_by_exception ( LvalueRef::bind(this.clone()) , )
        } {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
    pub fn emplace_12_1_struct_ThrowOnCopy_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<ThrowOnCopy_7>,
    ) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            object!(
                value,
                std_any::constructor_4_1(LvalueRef::bind((args).clone()))
            );
            {
                std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::__construct_19_1_class_std_any ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( value .as_pointer() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_44(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_1_struct_X_0(
        this: LvalueRef<Self>,
        args: RvalueRef<X_9>,
    ) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            object!(
                value,
                std_any::constructor_4_2(RvalueRef::bind((args).clone()))
            );
            {
                std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::__construct_19_1_class_std_any ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( value .as_pointer() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_44(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_1_struct_ThrowOnCopy_ref_0_2(
        this: LvalueRef<Self>,
        args: LvalueRef<ThrowOnCopy_10>,
    ) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            object!(
                value,
                std_any::constructor_4_3(LvalueRef::bind((args).clone()))
            );
            {
                std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::__construct_19_1_class_std_any ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( value .as_pointer() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_44(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_2_struct_X_0(
        this: LvalueRef<Self>,
        args: RvalueRef<X_45>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            object!(value, std_shared_ptr_int_, |value| ({
                X_45::to_std_shared_ptr_int_(LvalueRef::bind((args).clone()), value.clone())
            }));
            {
                std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::__construct_19_2_class_std_shared_ptr_int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( value .as_pointer() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_46(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_1_struct_ThrowOnCopy_ref_0_3(
        this: LvalueRef<Self>,
        args: LvalueRef<ThrowOnCopy_11>,
    ) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            object!(
                value,
                std_any::constructor_4_4(LvalueRef::bind((args).clone()))
            );
            {
                std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::__construct_19_1_class_std_any ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( value .as_pointer() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_44(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_3_struct_X_0(
        this: LvalueRef<Self>,
        args: RvalueRef<X_47>,
    ) -> LvalueRef<std_function_int____> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            object!(value, std_function_int____, |value| ({
                X_47::to_std_function_int____(LvalueRef::bind((args).clone()), value.clone())
            }));
            {
                std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::__construct_19_3_class_std_function_int__void__ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( value .as_pointer() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_48(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_14_class_std_any_struct_ThrowOnCopy_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<ThrowOnCopy_7>,
    ) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return LvalueRef ::bind ( (  { std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_12_1_struct_ThrowOnCopy_ref_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (args ).clone() ) , ) }   ).as_pointer() ) ;
    }
    pub fn emplace_14_class_std_any_struct_X_0(
        this: LvalueRef<Self>,
        args: RvalueRef<X_9>,
    ) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return LvalueRef ::bind ( (  { std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_12_1_struct_X_0 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , ) }   ).as_pointer() ) ;
    }
    pub fn emplace_14_class_std_any_struct_ThrowOnCopy_ref_0_2(
        this: LvalueRef<Self>,
        args: LvalueRef<ThrowOnCopy_10>,
    ) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return LvalueRef ::bind ( (  { std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_12_1_struct_ThrowOnCopy_ref_0_2 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (args ).clone() ) , ) }   ).as_pointer() ) ;
    }
    pub fn emplace_14_class_std_shared_ptr_int__struct_X_0(
        this: LvalueRef<Self>,
        args: RvalueRef<X_45>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return LvalueRef ::bind ( (  { std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_12_2_struct_X_0 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , ) }   ).as_pointer() ) ;
    }
    pub fn emplace_14_class_std_any_struct_ThrowOnCopy_ref_0_3(
        this: LvalueRef<Self>,
        args: LvalueRef<ThrowOnCopy_11>,
    ) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return LvalueRef ::bind ( (  { std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_12_1_struct_ThrowOnCopy_ref_0_3 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (args ).clone() ) , ) }   ).as_pointer() ) ;
    }
    pub fn emplace_14_class_std_function_int__void___struct_X_0(
        this: LvalueRef<Self>,
        args: RvalueRef<X_47>,
    ) -> LvalueRef<std_function_int____> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return LvalueRef ::bind ( (  { std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_12_3_struct_X_0 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , ) }   ).as_pointer() ) ;
    }
    fn __construct_19_1_class_std_any(this: LvalueRef<Self>, args: RvalueRef<std_any>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_12(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_44(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __construct_19_2_class_std_shared_ptr_int_(
        this: LvalueRef<Self>,
        args: RvalueRef<std_shared_ptr_int_>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_13(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_46(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(2_u64 as u8);
    }
    fn __construct_19_3_class_std_function_int__void__(
        this: LvalueRef<Self>,
        args: RvalueRef<std_function_int____>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_14(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_48(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(3_u64 as u8);
    }
}
impl std_variant_int__ThrowOnCopy_ {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_true__int__ThrowOnCopy_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_1.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
    }
}
impl std_variant_int__ThrowOnCopy_ {
    pub fn constructor_5_2(this: Ptr<Self>, mut _a0: std_in_place_type_t_ThrowOnCopy_) {
        std___cpp2rust_variant_storage_true__int__ThrowOnCopy_::constructor_2_2(
            field_ptr!(this, __base),
            in_place_index_2.with(|rc| *rc.borrow()),
        );
    }
}
thread_local!(
    static __trivial_49: Value<bool> = Rc::new(RefCell::new((true) && (false)));
);
thread_local!(
    static __copies_51: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_53: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_55: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_57: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_variant_int__ThrowOnCopy_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_variant_storage_true__int__ThrowOnCopy_,
}
impl std_variant_int__ThrowOnCopy_ {
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if {
            std_variant_int__ThrowOnCopy_::valueless_by_exception(LvalueRef::bind(this.clone()))
        } {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
    pub fn operator_assign_11_struct_ThrowOnCopy_ref_0_1_0(
        this: LvalueRef<Self>,
        value: LvalueRef<ThrowOnCopy_16>,
    ) -> LvalueRef<std_variant_int__ThrowOnCopy_> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
            assign!(
                *({
                    __cpp2rust_alternative_59(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer() = value
            );
        } else {
            {
                temporary!(__tmp_3: Value<ThrowOnCopy_16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __object = this.clone();
                    temporary!(
                        __tmp_3,
                        ThrowOnCopy_16::constructor_2(
                            __tmp_3.as_pointer(),
                            LvalueRef::bind((value).clone())
                        )
                    );
                    std_variant_int__ThrowOnCopy_::emplace_12_1_struct_ThrowOnCopy_0(
                        LvalueRef::bind(__object),
                        RvalueRef::bind(__tmp_3.as_pointer()),
                    )
                }
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn emplace_12_0_const_int_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            {
                std___cpp2rust_variant_storage_true__int__ThrowOnCopy_::__reset(LvalueRef::bind(
                    field_ptr!(this, __base),
                ))
            };
            {
                std_variant_int__ThrowOnCopy_::__construct_19_0_const_int_ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_1_struct_ThrowOnCopy_0(
        this: LvalueRef<Self>,
        args: RvalueRef<ThrowOnCopy_16>,
    ) -> LvalueRef<ThrowOnCopy_16> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_true__int__ThrowOnCopy_::__reset(LvalueRef::bind(
                    field_ptr!(this, __base),
                ))
            };
            {
                std_variant_int__ThrowOnCopy_::__construct_19_1_struct_ThrowOnCopy(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_59(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    fn __construct_19_1_struct_ThrowOnCopy(this: LvalueRef<Self>, args: RvalueRef<ThrowOnCopy_16>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_15(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_59(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __construct_19_0_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_17(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(0_u64 as u8);
    }
    fn __emplace_copy_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__ThrowOnCopy_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) != 0_u64 {
                {
                    std_variant_int__ThrowOnCopy_::__emplace_copy_22_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_variant_int__ThrowOnCopy_::emplace_12_0_const_int_ref_0(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(
                            ({
                                __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __base),
                                    __all
                                )))
                            })
                            .const_cast(),
                        ),
                    )
                };
            }
        }
    }
    fn __emplace_copy_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__ThrowOnCopy_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) != 1_u64 {
                {
                    std_variant_int__ThrowOnCopy_::__emplace_copy_22_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    temporary!(__tmp_4: Value<ThrowOnCopy_16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __object = this.clone();
                        temporary!(
                            __tmp_4,
                            ThrowOnCopy_16::constructor_2(
                                __tmp_4.as_pointer(),
                                LvalueRef::bind(
                                    ({
                                        __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                                            field_ptr!(other, __base),
                                            __all
                                        )))
                                    })
                                    .const_cast()
                                )
                            )
                        );
                        std_variant_int__ThrowOnCopy_::emplace_12_1_struct_ThrowOnCopy_0(
                            LvalueRef::bind(__object),
                            RvalueRef::bind(__tmp_4.as_pointer()),
                        )
                    }
                };
            }
        }
    }
    fn __emplace_copy_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__ThrowOnCopy_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            {
                std___cpp2rust_variant_storage_true__int__ThrowOnCopy_::__reset(LvalueRef::bind(
                    field_ptr!(this, __base),
                ))
            };
        }
    }
    fn __assign_23_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__ThrowOnCopy_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 0_u64 {
                let __rhs = ({
                    __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __base),
                        __all
                    )))
                })
                .const_cast()
                .read();
                ({
                    __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                {
                    std_variant_int__ThrowOnCopy_::__assign_23_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_23_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__ThrowOnCopy_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
                {
                    let _arg0: Ptr<ThrowOnCopy_16> = ({
                        __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .const_cast();
                    assign!(
                        *({
                            __cpp2rust_alternative_59(LvalueRef::bind(field_ptr!(
                                field_ptr!(this, __base),
                                __all
                            )))
                        })
                        .as_pointer() = *_arg0
                    )
                };
            } else {
                {
                    std_variant_int__ThrowOnCopy_::__assign_23_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_23_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__ThrowOnCopy_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
}
impl CopyAssignable for std_variant_int__ThrowOnCopy_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__ThrowOnCopy_>>,
    ) -> LvalueRef<std_variant_int__ThrowOnCopy_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if { field!(field!(this, __base), __index).read() as i32 } == {
            ({ (*other.upgrade().deref()).__base.__index } as i32)
        } {
            {
                std_variant_int__ThrowOnCopy_::__assign_23_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                std_variant_int__ThrowOnCopy_::__emplace_copy_22_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
pub fn __cpp2rust_index_among_63() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_64() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_64() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_65() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_66() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_66() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_67() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_68() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_68() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_69() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_69() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_70() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_71() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_71() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_72() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_72() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_73() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_73() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    pub static __cpp2rust_moves_into_variant_74: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_76: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_78: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_80: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_82: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_is_made_first_83: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((false) && (8usize <= 256_usize)) || (true))
                && (true)
                && (((true) && (true))
                    && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_87: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((false) && (16usize <= 256_usize)) || (true))
                && (true)
                && (((true) && (true))
                    && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_91: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((false) && (8usize <= 256_usize)) || (true))
                && (true)
                && (((true) && (true))
                    && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_95: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((false) && (1usize <= 256_usize)) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true)))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_99: Value<bool> = Rc::new(RefCell::new(
        (true)
            || ((((true) && (::std::mem::size_of::<i32>() <= 256_usize)) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true)))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_23: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_22: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_21: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_20: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_50: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (true),
    ));
);
impl std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        this.write({ let __u: Value<std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____> = Rc::new(RefCell::new(<std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____::first(__u.as_pointer()).write(  args.read()  ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(16)]
    pub rest: std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____,
}
impl std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn rest(
        this: Ptr<Self>,
    ) -> Ptr<std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____> {
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____ {}
impl Destructible
    for std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub first: std_any,
    #[object]
    #[offset(0)]
    #[byte_size(16)]
    pub rest: std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____,
    #[object]
    __active: ::libcc2rs::ActiveMember,
}
impl std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<std_any> {
        this.set_active_member(|u| &u.__active, 1);
        field_ptr!(this, first)
    }
    pub fn rest(
        this: Ptr<Self>,
    ) -> Ptr<std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____> {
        this.set_active_member(|u| &u.__active, 2);
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____ {}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(16)]
    pub first: std_shared_ptr_int_,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub rest: std___cpp2rust_union_false__std_function_int_____,
    #[object]
    __active: ::libcc2rs::ActiveMember,
}
impl std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<std_shared_ptr_int_> {
        this.set_active_member(|u| &u.__active, 1);
        field_ptr!(this, first)
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false__std_function_int_____> {
        this.set_active_member(|u| &u.__active, 2);
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____ {}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_union_false__std_function_int_____ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub first: std_function_int____,
}
impl std___cpp2rust_union_false__std_function_int_____ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<std_function_int____> {
        field_ptr!(this, first)
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_false__std_function_int_____ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct std___cpp2rust_union_false_ {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_false_ {}
impl std___cpp2rust_union_true__int__ThrowOnCopy_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        this.write({
            let __u: Value<std___cpp2rust_union_true__int__ThrowOnCopy_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_true__int__ThrowOnCopy_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_true__int__ThrowOnCopy_::first(__u.as_pointer())
                .write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
impl std___cpp2rust_union_true__int__ThrowOnCopy_ {
    pub fn construct_2(this: Ptr<Self>, mut _a0: std_in_place_index_t_1_) {
        this.write(
            <std___cpp2rust_union_true__int__ThrowOnCopy_ as ZeroInitialization>::zero_init(),
        );
        std___cpp2rust_union_true__ThrowOnCopy_::construct_1(
            std___cpp2rust_union_true__int__ThrowOnCopy_::rest(this.clone()),
            in_place_index_1.with(|rc| *rc.borrow()),
        );
    }
}
#[derive(
    TypeTraits,
    VaArg,
    FnPtrArg,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
    Record,
    Clone,
    ZeroInitialization,
)]
#[byte_size(4)]
pub struct std___cpp2rust_union_true__int__ThrowOnCopy_ {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__int__ThrowOnCopy_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true__ThrowOnCopy_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__int__ThrowOnCopy_ {}
impl std___cpp2rust_union_true__ThrowOnCopy_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_) {
        this.write({
            let __u: Value<std___cpp2rust_union_true__ThrowOnCopy_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_true__ThrowOnCopy_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_true__ThrowOnCopy_::first(__u.as_pointer())
                .write(<ThrowOnCopy_16>::default());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
#[derive(
    TypeTraits,
    VaArg,
    FnPtrArg,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
    Record,
    Clone,
    ZeroInitialization,
)]
#[byte_size(1)]
pub struct std___cpp2rust_union_true__ThrowOnCopy_ {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__ThrowOnCopy_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<ThrowOnCopy_16> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__ThrowOnCopy_ {}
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
pub fn __cpp2rust_alternative_60(
    all: LvalueRef<std___cpp2rust_union_true__int__ThrowOnCopy_>,
) -> LvalueRef<i32> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_true__int__ThrowOnCopy_::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_128(
    all: LvalueRef<
        std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____,
    >,
) -> LvalueRef<i32> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_44(
    all: LvalueRef<
        std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____,
    >,
) -> LvalueRef<std_any> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_129 ( LvalueRef ::bind ( (std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_129(
    all: LvalueRef<std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____>,
) -> LvalueRef<std_any> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_46(
    all: LvalueRef<
        std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____,
    >,
) -> LvalueRef<std_shared_ptr_int_> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_130 ( LvalueRef ::bind ( (std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_130(
    all: LvalueRef<std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____>,
) -> LvalueRef<std_shared_ptr_int_> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_131 ( LvalueRef ::bind ( (std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_131(
    all: LvalueRef<std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____>,
) -> LvalueRef<std_shared_ptr_int_> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____::first(
                all.clone(),
            ))
            .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_48(
    all: LvalueRef<
        std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____,
    >,
) -> LvalueRef<std_function_int____> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_132 ( LvalueRef ::bind ( (std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_132(
    all: LvalueRef<std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____>,
) -> LvalueRef<std_function_int____> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_133 ( LvalueRef ::bind ( (std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_133(
    all: LvalueRef<std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____>,
) -> LvalueRef<std_function_int____> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_134(LvalueRef::bind(
                    (std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_134(
    all: LvalueRef<std___cpp2rust_union_false__std_function_int_____>,
) -> LvalueRef<std_function_int____> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_function_int_____::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_61(
    all: LvalueRef<Const<std___cpp2rust_union_true__int__ThrowOnCopy_>>,
) -> LvalueRef<Const<i32>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_true__int__ThrowOnCopy_::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_59(
    all: LvalueRef<std___cpp2rust_union_true__int__ThrowOnCopy_>,
) -> LvalueRef<ThrowOnCopy_16> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_135(LvalueRef::bind(
                    (std___cpp2rust_union_true__int__ThrowOnCopy_::rest(all.clone())).clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_135(
    all: LvalueRef<std___cpp2rust_union_true__ThrowOnCopy_>,
) -> LvalueRef<ThrowOnCopy_16> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_true__ThrowOnCopy_::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_62(
    all: LvalueRef<Const<std___cpp2rust_union_true__int__ThrowOnCopy_>>,
) -> LvalueRef<Const<ThrowOnCopy_16>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_136(LvalueRef::bind(
                    (std___cpp2rust_union_true__int__ThrowOnCopy_::rest(all.clone())).clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_136(
    all: LvalueRef<Const<std___cpp2rust_union_true__ThrowOnCopy_>>,
) -> LvalueRef<Const<ThrowOnCopy_16>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_true__ThrowOnCopy_::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
impl
    std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____
{
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____::construct_1(field_ptr!(this, __all), index , RvalueRef::bind((args ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
            }
        });
        field!(this, __index).write(0_u64 as u8);
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____
{
    #[offset(0)]
    #[byte_size(16)]
    pub __all: std___cpp2rust_union_false__int__std_any__std_shared_ptr_int___std_function_int_____,
    #[offset(16)]
    pub __index: u8,
}
impl
    std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____
{
    pub fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__destroy_7_0 ( LvalueRef::bind(this.clone()) , )
        };
    }
    pub fn __destroy_7_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 0_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                _ = ({ __cpp2rust_alternative_128(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer();
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__destroy_7_1 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 1_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                {
                    <std_any as Destructible>::destroy(LvalueRef::bind(
                        ({ __cpp2rust_alternative_44(LvalueRef::bind(field_ptr!(this, __all))) })
                            .as_pointer(),
                    ))
                };
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__destroy_7_2 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 2_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                {
                    <std_shared_ptr_int_ as Destructible>::destroy(LvalueRef::bind(
                        ({ __cpp2rust_alternative_46(LvalueRef::bind(field_ptr!(this, __all))) })
                            .as_pointer(),
                    ))
                };
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__destroy_7_3 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_3(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 3_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                {
                    <std_function_int____ as Destructible>::destroy(LvalueRef::bind(
                        ({ __cpp2rust_alternative_48(LvalueRef::bind(field_ptr!(this, __all))) })
                            .as_pointer(),
                    ))
                };
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__destroy_7_4 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_4(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
}
impl Destructible for std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_variant_storage_false__int__std_any__std_shared_ptr_int___std_function_int_____::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
} }
impl std___cpp2rust_variant_storage_true__int__ThrowOnCopy_ {
    pub fn constructor_2_2(this: Ptr<Self>, mut index: std_in_place_index_t_1_) {
        std___cpp2rust_union_true__int__ThrowOnCopy_::construct_2(field_ptr!(this, __all), index);
        field!(this, __index).write(1_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_true__int__ThrowOnCopy_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_true__int__ThrowOnCopy_::construct_1(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        field!(this, __index).write(0_u64 as u8);
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_variant_storage_true__int__ThrowOnCopy_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __all: std___cpp2rust_union_true__int__ThrowOnCopy_,
    #[offset(4)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__int__ThrowOnCopy_ {
    pub fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __index).write((18446744073709551615 as usize) as u8);
    }
}
impl std_variant_int__std_any__std_shared_ptr_int___std_function_int_____ {}
impl std_variant_int__ThrowOnCopy_ {}
impl std_variant_int__ThrowOnCopy_ {}
pub fn get_137(v: LvalueRef<std_variant_int__ThrowOnCopy_>) -> LvalueRef<i32> {
    let v = v.as_pointer();
    if ({ std_variant_int__ThrowOnCopy_::index(LvalueRef::bind((v).clone())) }) != (0_u64 as usize)
    {
        {
            throwing___throw_bad_variant_access_138()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn bad_139(
    v: LvalueRef<std_variant_int__std_any__std_shared_ptr_int___std_function_int_____>,
) -> bool {
    let v = v.as_pointer();
    match ::libcc2rs::catch::<()>(&["i"], || {
        {
            let t: Value<ThrowOnCopy_7> = Rc::new(RefCell::new(<ThrowOnCopy_7>::default()));
            {
                std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_14_class_std_any_struct_ThrowOnCopy_ref_0 ( LvalueRef::bind((v ).clone()) , LvalueRef ::bind ( t .as_pointer() ) , )
            };
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                return {
                    std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::valueless_by_exception ( LvalueRef::bind((v ).clone()) , )
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    return false;
}
pub fn bad_140(
    v: LvalueRef<std_variant_int__std_any__std_shared_ptr_int___std_function_int_____>,
) -> bool {
    let v = v.as_pointer();
    match ::libcc2rs::catch::<()>(&["i"], || {
        {
            {
                temporary!(__tmp_5: Value<X_45 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_5 = Rc::new(RefCell::new(<X_45>::default())));
                    std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_14_class_std_shared_ptr_int__struct_X_0 ( LvalueRef::bind((v ).clone()) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , )
                }
            };
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                return {
                    std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::valueless_by_exception ( LvalueRef::bind((v ).clone()) , )
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    return false;
}
pub fn bad_141(
    v: LvalueRef<std_variant_int__std_any__std_shared_ptr_int___std_function_int_____>,
) -> bool {
    let v = v.as_pointer();
    match ::libcc2rs::catch::<()>(&["i"], || {
        {
            {
                temporary!(__tmp_6: Value<X_47 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_6 = Rc::new(RefCell::new(<X_47>::default())));
                    std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::emplace_14_class_std_function_int__void___struct_X_0 ( LvalueRef::bind((v ).clone()) , RvalueRef ::bind ( __tmp_6.as_pointer() ) , )
                }
            };
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                return {
                    std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::valueless_by_exception ( LvalueRef::bind((v ).clone()) , )
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    return false;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct X_9 {}
impl X_9 {
    pub fn to_std_any(this: LvalueRef<Const<Self>>, __return: Ptr<std_any>) {
        let this = this.const_cast();
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct ThrowOnCopy_7 {}
impl ThrowOnCopy_7 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<ThrowOnCopy_7>>) {
        let _a0 = _a0.const_cast();
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
    }
}
impl Default for ThrowOnCopy_7 {
    fn default() -> Self {
        { ThrowOnCopy_7 {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct X_45 {}
impl X_45 {
    pub fn to_std_shared_ptr_int_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_shared_ptr_int_>,
    ) {
        let this = this.const_cast();
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct ThrowOnCopy_10 {}
impl ThrowOnCopy_10 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<ThrowOnCopy_10>>) {
        let _a0 = _a0.const_cast();
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
    }
}
impl Default for ThrowOnCopy_10 {
    fn default() -> Self {
        { ThrowOnCopy_10 {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct X_47 {}
impl X_47 {
    pub fn to_std_function_int____(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_function_int____>,
    ) {
        let this = this.const_cast();
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct ThrowOnCopy_11 {}
impl ThrowOnCopy_11 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<ThrowOnCopy_11>>) {
        let _a0 = _a0.const_cast();
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
    }
}
impl Default for ThrowOnCopy_11 {
    fn default() -> Self {
        { ThrowOnCopy_11 {} }
    }
}
pub fn plain_142() -> i32 {
    return 3;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        v,
        std_variant_int__std_any__std_shared_ptr_int___std_function_int_____,
        |v| {
            temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::constructor_4_1(
                v.clone(),
                RvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(3)))),
            )
        }
    );
    printf!(
        b"%d ",
        ({ bad_139(LvalueRef::bind(v.as_pointer()),) }) as i32
    );
    printf!(
        b"%d ",
        ({ bad_140(LvalueRef::bind(v.as_pointer()),) }) as i32
    );
    printf!(
        b"%d %zu\n",
        ({ bad_141(LvalueRef::bind(v.as_pointer()),) }) as i32,
        {
            std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::index(
                LvalueRef::bind(v.as_pointer()),
            )
        }
    );
    object!(
        v1,
        std_variant_int__ThrowOnCopy_::constructor_5_2(in_place_type_0.with(|rc| *rc.borrow()))
    );
    object!(v2, std_variant_int__ThrowOnCopy_, |v2| {
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_int__ThrowOnCopy_::constructor_4_1(
            v2.clone(),
            RvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(2)))),
        )
    });
    match ::libcc2rs::catch::<()>(&["i"], || {
        assign!(v2 = v1);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                printf!(
                    b"%zu %d\n",
                    { std_variant_int__ThrowOnCopy_::index(LvalueRef::bind(v2.as_pointer()),) },
                    ({ get_137(LvalueRef::bind(v2.as_pointer()),) })
                        .as_pointer()
                        .read()
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["i"], || {
        let toc: Value<ThrowOnCopy_16> = Rc::new(RefCell::new(<ThrowOnCopy_16>::default()));
        std_variant_int__ThrowOnCopy_::operator_assign_11_struct_ThrowOnCopy_ref_0_1_0(
            LvalueRef::bind(v2.as_pointer()),
            LvalueRef::bind(toc.as_pointer()),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                printf!(
                    b"%zu %d\n",
                    { std_variant_int__ThrowOnCopy_::index(LvalueRef::bind(v2.as_pointer()),) },
                    ({ get_137(LvalueRef::bind(v2.as_pointer()),) })
                        .as_pointer()
                        .read()
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(
        f,
        std_function_int____::constructor_5_1(FnPtr::<fn() -> i32>::new(plain_142))
    );
    printf!(
        b"%d %d %d\n",
        (({ std_function_int____::target_15_void(LvalueRef::bind(f.as_pointer()),) }).is_null())
            as i32,
        (({ std_function_int____::target_15_int__void_(LvalueRef::bind(f.as_pointer()),) })
            .is_null()) as i32,
        {
            (({ std_function_int____::target_15_int__ptr__void_(LvalueRef::bind(f.as_pointer())) })
                .read())
            .call()
        }
    );
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
#[byte_size(1)]
pub struct ThrowOnCopy_16 {}
impl ThrowOnCopy_16 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<ThrowOnCopy_16>>) {
        let _a0 = _a0.const_cast();
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<ThrowOnCopy_16>) {
        let _a0 = _a0.as_pointer();
    }
}
impl CopyAssignable for ThrowOnCopy_16 {
    fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<ThrowOnCopy_16>>,
    ) -> LvalueRef<ThrowOnCopy_16> {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        ::libcc2rs::throw(
            Ptr::alloc(Ptr::<i8>::from_string_literal(b"no")),
            "const char *",
            [
                ("PKc", |__p| Box::new(__p)),
                ("PKv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
            ],
        );
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for ThrowOnCopy_16 {
    fn default() -> Self {
        { ThrowOnCopy_16 {} }
    }
}
pub fn type_info_of_8(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        {
            throwing___throw_bad_typeid_145()
        };
    }
    {
        let mut node: Ptr<Node_143> = (*first_144.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_143 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_144.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_144.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_144.with(Value::clone).borrow(), info));
}
pub fn throwing___throw_bad_typeid_145() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_typeid as ZeroInitialization>::zero_init());
            std_bad_typeid::constructor_1(__p.clone());
            __p
        },
        "std::bad_typeid",
        [
            ("St10bad_typeid", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_variant_access_138() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_variant_access as ZeroInitialization>::zero_init());
            std_bad_variant_access::constructor_1(__p.clone());
            __p
        },
        "std::bad_variant_access",
        [
            ("St18bad_variant_access", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_143 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_143>,
}
thread_local!(
    static first_144: Value<Ptr<Node_143>> = Rc::new(RefCell::new(Ptr::<Node_143>::null()));
);
impl Destructible
    for std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____
{
    fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std___cpp2rust_union_false__std_any__std_shared_ptr_int___std_function_int_____::destroy is never defined"
        )
    }
}
impl Destructible for std___cpp2rust_union_false__std_function_int_____ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!("std___cpp2rust_union_false__std_function_int_____::destroy is never defined")
    }
}
impl Destructible for std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std___cpp2rust_union_false__std_shared_ptr_int___std_function_int_____::destroy is never defined"
        )
    }
}
impl MoveAssignable for std_variant_int__ThrowOnCopy_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__ThrowOnCopy_::move_assign is never defined")
    }
}
impl CopyAssignable for std_variant_int__std_any__std_shared_ptr_int___std_function_int_____ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_variant_int__std_any__std_shared_ptr_int___std_function_int_____ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_variant_int__std_any__std_shared_ptr_int___std_function_int_____::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_type_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = in_place_index_2.with(|_| ());
    let _ = value_3.with(|_| ());
    let _ = value_4.with(|_| ());
    let _ = value_5.with(|_| ());
    let _ = value_6.with(|_| ());
    let _ = variant_npos_18.with(|_| ());
    let _ = __trivial_19.with(|_| ());
    let _ = __copies_24.with(|_| ());
    let _ = __moves_29.with(|_| ());
    let _ = __copy_assigns_34.with(|_| ());
    let _ = __move_assigns_39.with(|_| ());
    let _ = __trivial_49.with(|_| ());
    let _ = __copies_51.with(|_| ());
    let _ = __moves_53.with(|_| ());
    let _ = __copy_assigns_55.with(|_| ());
    let _ = __move_assigns_57.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_74.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_76.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_78.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_80.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_82.with(|_| ());
    let _ = __cpp2rust_is_made_first_83.with(|_| ());
    let _ = __cpp2rust_is_made_first_87.with(|_| ());
    let _ = __cpp2rust_is_made_first_91.with(|_| ());
    let _ = __cpp2rust_is_made_first_95.with(|_| ());
    let _ = __cpp2rust_is_made_first_99.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_23.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_22.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_21.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_20.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_50.with(|_| ());
}
