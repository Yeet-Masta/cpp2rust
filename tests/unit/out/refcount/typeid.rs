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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(__p.clone()));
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
impl Polymorphic for std_exception {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_exception>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
    pub fn operator_ne(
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
        }) != 0);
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_exception> for std_bad_typeid {
    fn upcast(__p: Ptr<std_bad_typeid>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_typeid> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_typeid> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base))
        })
    }
}
impl Polymorphic for std_bad_typeid {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_typeid>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
impl std___any_holder_double_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: std___any_construct, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        std___any_value::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_double_::__VTABLE_0));
        field!(this, value).write((args.read()));
    }
}
impl std___any_holder_double_ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<f64>>,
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
            .write(VPtr::new(&std___any_holder_double_::__VTABLE_0));
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___any_holder_double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___any_value,
    #[offset(8)]
    pub value: f64,
}
impl std___any_holder_double_ {
    const __VTABLE_0: std___any_value_VTable =
        std___any_value_VTable {
            __type: TypeInfo::of::<std___any_holder_double_>(c"St12__any_holderIdE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___any_holder_double_>(offset_of_field!(
                    std___any_holder_double_,
                    __base
                ));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___any_holder_double_>() {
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
                let __p = (__this).derived_ptr::<std___any_holder_double_>(offset_of_field!(
                    std___any_holder_double_,
                    __base
                ));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___any_holder_double_>(offset_of_field!(
                    std___any_holder_double_,
                    __base
                ));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            clone: |__this| {
                std___any_holder_double_::clone(LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___any_holder_double_>(
                        offset_of_field!(std___any_holder_double_, __base),
                    ),
                ))
            },
            type_: |__this| {
                std___any_holder_double_::type_(LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___any_holder_double_>(
                        offset_of_field!(std___any_holder_double_, __base),
                    ),
                ))
            },
        };
    pub fn clone_virtual(this: LvalueRef<Const<std___any_holder_double_>>) -> Ptr<std___any_value> {
        std___any_value::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_holder_double_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___any_value> for std___any_holder_double_ {
    fn upcast(__p: Ptr<std___any_holder_double_>) -> Ptr<std___any_value> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___any_holder_double_> for std___any_value {
    fn downcast(__p: Ptr<std___any_value>) -> Ptr<std___any_holder_double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___any_holder_double_>(offset_of_field!(
                std___any_holder_double_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___any_holder_double_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___any_holder_double_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___any_holder_double_ {
    fn delete_virtual(__p: Ptr<std___any_holder_double_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___any_holder_double_ {
    fn destroy_virtual(this: LvalueRef<std___any_holder_double_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_double_ {
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___any_value> {
        let this = this.const_cast();
        return ({
            let __p = Ptr::alloc(<std___any_holder_double_ as ZeroInitialization>::zero_init());
            std___any_holder_double_::constructor_1_2(
                __p.clone(),
                <std___any_construct>::default(),
                LvalueRef::bind(field_ptr!(this, value)),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"d")) }).const_cast(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_holder_double_>>) {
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
            .write(VPtr::new(&std___any_holder_double_::__VTABLE_0));
        field!(this, value).write(_a0.with(|__s| __s.value));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___any_holder_double_>) {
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
            .write(VPtr::new(&std___any_holder_double_::__VTABLE_0));
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
    }
}
impl std_any {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<f64>) {
        let value = value.as_pointer();
        field!(this, value_).write(
            ({
                let __p = Ptr::alloc(<std___any_holder_double_ as ZeroInitialization>::zero_init());
                std___any_holder_double_::constructor_1_1(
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
        let _noexcept = ::libcc2rs::NoExcept::new();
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_,
}
impl
    std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false__
{
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false__ { type DifferenceType = isize ; type ValueType = (Value<std_type_index>, Value<i32>) ; type Pointer = Ptr< (Value<std_type_index>, Value<i32>) > ; type Reference = LvalueRef<(Value<std_type_index>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true__ { type DifferenceType = isize ; type ValueType = (Value<std_type_index>, Value<i32>) ; type Pointer = Ptr< (Value<std_type_index>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<std_type_index>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_type_index_ {}
impl std_equal_to_std_type_index_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_type_index>>,
        b: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({
            std_type_index::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_type_index_ {}
impl std_less_std_type_index_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_type_index>>,
        b: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({
            std_type_index::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>>,
    args: LvalueRef<Const<(Value<std_type_index>, Value<Vec<i8>>)>>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<std_type_index>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___::constructor_2_2(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<std_type_index>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_type_index__int__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<std_type_index>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_type_index__int__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<i32>)>>>,
    args: RvalueRef<(Value<std_type_index>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_type_index__int__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>>,
    args: LvalueRef<(Value<std_type_index>, Value<Vec<i8>>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___::constructor_1_3(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>>,
    args: RvalueRef<(Value<std_type_index>, Value<Vec<i8>>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___::constructor_1_4(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_8(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>>,
    mut object: Ptr<
        std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___,
    >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_9(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_10(
    __return: Ptr<CxxAllocator<(Value<std_type_index>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_11(
    __return: Ptr<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_12(
    a: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_13(
    a: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_14(
    a: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_15(
    a: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_16(
    allocator: LvalueRef<CxxAllocator<(Value<std_type_index>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<std_type_index>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_17(
    allocator: LvalueRef<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>,
    other: LvalueRef<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_18(
    allocator: LvalueRef<CxxAllocator<(Value<std_type_index>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_19(
    allocator: LvalueRef<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_type_index__std_basic_string_char__ {}
impl std___cpp2rust_key_of_map_std_type_index__std_basic_string_char__ {
    pub fn key(
        value: LvalueRef<Const<(Value<std_type_index>, Value<Vec<i8>>)>>,
    ) -> LvalueRef<Const<std_type_index>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_type_index__int_ {}
impl std___cpp2rust_key_of_map_std_type_index__int_ {
    pub fn key(
        value: LvalueRef<Const<(Value<std_type_index>, Value<i32>)>>,
    ) -> LvalueRef<Const<std_type_index>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_:
        Ptr<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_8 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<std_type_index>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<std_type_index>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<std_type_index>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_9 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<std_type_index>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char_____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char_____std_pair_const_std_type_index__std_basic_string_char____std_allocator_std_pair_const_std_type_index__std_basic_string_char____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__int____std_pair_const_std_type_index__int___std_allocator_std_pair_const_std_type_index__int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_link {
    #[offset(0)]
    #[byte_size(8)]
    pub parent: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub left: Ptr<std___cpp2rust_tree_link>,
    #[offset(16)]
    #[byte_size(8)]
    pub right: Ptr<std___cpp2rust_tree_link>,
    #[offset(24)]
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        {
            std___cpp2rust_tree_link {
                parent: Ptr::<std___cpp2rust_tree_link>::null(),
                left: Ptr::<std___cpp2rust_tree_link>::null(),
                right: Ptr::<std___cpp2rust_tree_link>::null(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<std_type_index>, Value<i32>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<std_type_index>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<std_type_index>,
    ) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()))
                .write((*key.upgrade().deref()).clone());
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(16)]
    pub value: (Value<std_type_index>, Value<i32>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_type_index__int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__>(
                offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_const_std_type_index__int__,
                    __base
                ),
            )
        })
    }
}
pub fn __cpp2rust_tree_next_20(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((link.with(|__s| __s.right.clone())).is_null()) {
        link = link.with(|__s| __s.right.clone());
        'loop_: while !((link.with(|__s| __s.left.clone())).is_null()) {
            link = link.with(|__s| __s.left.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return if ({ link.with(|__s| __s.right.clone()) } != { (parent).clone() }) {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_21(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (link.with(|__s| __s.red))
        && (((link.with(|__s| __s.parent.clone())).is_null())
            || ({
                link.with(|__s| __s.parent.clone())
                    .with(|__s| __s.parent.clone())
            } == { (link).clone() }))
    {
        return link.with(|__s| __s.right.clone());
    }
    if !((link.with(|__s| __s.left.clone())).is_null()) {
        link = link.with(|__s| __s.left.clone());
        'loop_: while !((link.with(|__s| __s.right.clone())).is_null()) {
            link = link.with(|__s| __s.right.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_22(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = from.with(|__s| __s.parent.clone());
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((to).clone());
    } else if ({ (from).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_23(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_22((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_24(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_22((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_25(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.left.clone()) }) {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.right.clone()) }) {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { header.with(|__s| __s.parent.clone()) })
        && (link.with(|__s| __s.parent.clone()).with(|__s| __s.red))
    {
        parent = link.with(|__s| __s.parent.clone());
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.parent.clone());
        let mut parent_left: bool =
            ({ (parent).clone() } == { grandparent.with(|__s| __s.left.clone()) });
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            grandparent.with(|__s| __s.right.clone())
        } else {
            grandparent.with(|__s| __s.left.clone())
        };
        if (!((uncle).is_null())) && (uncle.with(|__s| __s.red)) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
                ({ __cpp2rust_tree_rotate_left_23((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_24((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_24((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_23((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<std_type_index>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_std_type_index__int__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<(Value<std_type_index>, Value<i32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_std_type_index__int__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_20(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_20(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<std_type_index>, Value<i32>);
    type Pointer = Ptr<(Value<std_type_index>, Value<i32>)>;
    type Reference = LvalueRef<(Value<std_type_index>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_>,
        >,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<std_type_index>, Value<i32>);
    type Pointer = Ptr<(Value<std_type_index>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<std_type_index>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_26(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_type_index_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<std_type_index>, Value<i32>)>,
}
impl std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_type_index_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_10 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_type_index >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__lower_bound_79_class_std_type_index ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_26 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__new_75_struct_std_pair_const_class_std_type_index__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<std_type_index >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_type_index__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_type_index__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_21 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_type_index__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_25 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_type_index__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ = ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_type_index__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_2, ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_type_index__int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__new_75_const_struct_std_pair_const_class_std_type_index__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_type_index__int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_class_std_type_index ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_type_index >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_class_std_type_index__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<std_type_index>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_type_index__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<std_type_index>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_type_index ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_type_index__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_type_index_,
}
impl std_map_std_type_index__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ , }
impl Upcast<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_> for std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ {  fn upcast(__p: Ptr< std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ > ) -> Ptr< std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___> for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_ > ) -> Ptr< std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___>(offset_of_field!(std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___, __base))) } }
impl std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<std_type_index >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_4: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(((*((*temporary!(__tmp_4, ( { std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_4.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_>, Value<bool>) > , key: RvalueRef<std_type_index >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___::__try_emplace_12_class_std_type_index ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_class_std_type_index ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_>, Value<bool>) > , key: RvalueRef<std_type_index >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_5: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_5 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::__new_75_struct_std___cpp2rust_mapped_class_std_type_index ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_type_index_ {}
impl std_hash_std_type_index_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        index: LvalueRef<Const<std_type_index>>,
    ) -> usize {
        let this = this.const_cast();
        let index = index.const_cast();
        return ({ std_type_index::hash_code(LvalueRef::bind((index).clone())) });
    }
}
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_B_ {}
impl std_default_delete_B_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<B>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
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
pub struct std_default_delete_M_ {}
impl std_default_delete_M_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<M>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((24usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base_1), __base));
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
pub struct std___unique_ptr_data_M_ptr__std_default_delete_M___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<M>,
}
impl std___unique_ptr_data_M_ptr__std_default_delete_M___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<M>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<M>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_M_> =
            Rc::new(RefCell::new(<std_default_delete_M_>::default()));
        std_default_delete_M_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std___unique_ptr_data_B_ptr__std_default_delete_B___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<B>,
        _a1: LvalueRef<std___unique_ptr_data_M_ptr__std_default_delete_M___true_>,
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
pub struct std___unique_ptr_data_B_ptr__std_default_delete_B___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<B>,
}
impl std___unique_ptr_data_B_ptr__std_default_delete_B___true_ {
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<B>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_B_> =
            Rc::new(RefCell::new(<std_default_delete_B_>::default()));
        std_default_delete_B_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_B__std_default_delete_B__ {
    pub fn constructor_7_1(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_M__std_default_delete_M__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_B_ptr__std_default_delete_B___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_M__std_default_delete_M__::release(LvalueRef::bind((other).clone()))
            })
            .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base_1), __base)),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_B__std_default_delete_B__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_B_ptr__std_default_delete_B___true_,
}
impl std_unique_ptr_B__std_default_delete_B__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<B> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
}
impl Destructible for std_unique_ptr_B__std_default_delete_B__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_B_ptr__std_default_delete_B___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<B>::null());
    }
}
impl std_unique_ptr_M__std_default_delete_M__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<M>) {
        std___unique_ptr_data_M_ptr__std_default_delete_M___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_M__std_default_delete_M__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_M_ptr__std_default_delete_M___true_,
}
impl std_unique_ptr_M__std_default_delete_M__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<M> {
        let this = this.as_pointer();
        let mut p: Ptr<M> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<M>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_M__std_default_delete_M__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_M_ptr__std_default_delete_M___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<M>::null());
    }
}
pub fn make_unique_27(__return: Ptr<std_unique_ptr_M__std_default_delete_M__>) {
    std_unique_ptr_M__std_default_delete_M__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<M as ZeroInitialization>::zero_init());
        M::constructor_1(__p.clone());
        __p
    });
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_type_index {
    #[offset(0)]
    #[byte_size(8)]
    info_: Ptr<std_type_info>,
}
impl std_type_index {
    pub fn constructor_1(this: Ptr<Self>, info: LvalueRef<Const<std_type_info>>) {
        let info = info.const_cast();
        field!(this, info_).write((info).clone());
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return ({ std_type_info::name(LvalueRef::bind(this.with(|__s| __s.info_.clone()))) });
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ({ std_type_info::hash_code(LvalueRef::bind(this.with(|__s| __s.info_.clone()))) });
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::operator_eq(
                LvalueRef::bind(this.with(|__s| __s.info_.clone())),
                LvalueRef::bind(other.with(|__s| __s.info_.clone())),
            )
        });
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::operator_ne(
                LvalueRef::bind(this.with(|__s| __s.info_.clone())),
                LvalueRef::bind(other.with(|__s| __s.info_.clone())),
            )
        });
    }
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::before(
                LvalueRef::bind(this.with(|__s| __s.info_.clone())),
                LvalueRef::bind(other.with(|__s| __s.info_.clone())),
            )
        });
    }
    pub fn operator_gt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::before(
                LvalueRef::bind(other.with(|__s| __s.info_.clone())),
                LvalueRef::bind(this.with(|__s| __s.info_.clone())),
            )
        });
    }
    pub fn operator_le(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return !({
            std_type_info::before(
                LvalueRef::bind(other.with(|__s| __s.info_.clone())),
                LvalueRef::bind(this.with(|__s| __s.info_.clone())),
            )
        });
    }
    pub fn operator_ge(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return !({
            std_type_info::before(
                LvalueRef::bind(this.with(|__s| __s.info_.clone())),
                LvalueRef::bind(other.with(|__s| __s.info_.clone())),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        {
            std___cpp2rust_hash_link {
                next: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<std_type_index>, Value<Vec<i8>>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ {
    pub fn constructor_1_3(
        this: Ptr<Self>,
        args: LvalueRef<(Value<std_type_index>, Value<Vec<i8>>)>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ {
    pub fn constructor_1_4(
        this: Ptr<Self>,
        args: RvalueRef<(Value<std_type_index>, Value<Vec<i8>>)>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<std_type_index>,
    ) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()))
                .write((*key.upgrade().deref()).clone());
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(vec![0]);
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(40)]
    pub value: (Value<std_type_index>, Value<Vec<i8>>),
}
impl Upcast<std___cpp2rust_hash_link>
    for std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___
{
    fn upcast(
        __p: Ptr<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___>,
    ) -> Ptr<std___cpp2rust_hash_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___>
    for std___cpp2rust_hash_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_hash_link>,
    ) -> Ptr<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___, __base)))
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        field!(this, code).write({ (*_a0.upgrade().deref()).code });
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
pub fn __cpp2rust_next_bucket_count_28(mut n: usize) -> usize {
    if (n < 14_usize) {
        return (({
            let __idx0 = (n) as usize;
            small_29.with(|rc| rc.borrow()[__idx0])
        }) as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_30.with(|rc| rc.borrow()[__idx0])
        }) as usize)
            < n)
        {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return if (first
        < (::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize)))
    {
        (({
            let __idx0 = (first) as usize;
            primes_30.with(|rc| rc.borrow()[__idx0])
        }) as usize)
    } else {
        (n | 1_usize)
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<std_type_index>, Value<Vec<i8>>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_,
    > {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
    {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ = (( * this .upgrade().deref() ) ).clone() ;
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    type DifferenceType = isize;
    type ValueType = (Value<std_type_index>, Value<Vec<i8>>);
    type Pointer = Ptr<(Value<std_type_index>, Value<Vec<i8>>)>;
    type Reference = LvalueRef<(Value<std_type_index>, Value<Vec<i8>>)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____true_ {}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____true_
{
    type DifferenceType = isize;
    type ValueType = (Value<std_type_index>, Value<Vec<i8>>);
    type Pointer = Ptr<(Value<std_type_index>, Value<Vec<i8>>)>;
    type Reference = LvalueRef<Const<(Value<std_type_index>, Value<Vec<i8>>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub fn operator_ne_31(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_hash_link>,
    #[offset(8)]
    #[byte_size(8)]
    buckets_: Ptr<Ptr<std___cpp2rust_hash_link>>,
    #[offset(16)]
    bucket_count_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    max_load_factor_: f32,
    #[offset(40)]
    next_resize_: usize,
    #[offset(48)]
    #[byte_size(1)]
    hash_: std_hash_std_type_index_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_type_index_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)>,
}
impl std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<std_type_index>, Value<Vec<i8>>)> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_type_index_ >>, equal: LvalueRef<Const<std_equal_to_std_type_index_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__insert_all_72_const_struct_std_pair_const_class_std_type_index__class_std_basic_string_char____ptr ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , buckets , ) } ) ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { __cpp2rust_copied_11 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn insert_35 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_>, Value<bool>) > , value: LvalueRef<Const<(Value<std_type_index>, Value<Vec<i8>>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize = ( { std_hash_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_type_index__std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ > = ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__find_82_class_std_type_index ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_type_index__std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__attach ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__new_69_const_struct_std_pair_const_class_std_type_index__class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) } ) , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_6: Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_6 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_31 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_6.as_pointer() ) , ) } ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() , ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__new_69_struct_std_pair_const_class_std_type_index__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_type_index >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_type_index__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_28 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if ( ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) <= this .with(|__s| __s . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) ;
;
;
if ( ( this .with(|__s| __s . next_resize_ ) == 0_usize ) ) && ( ( size < 11_usize ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
if ( needed >= ( this .with(|__s| __s . bucket_count_ ) as f64 ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( count < ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ) { count = ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ > , ) { let this = this.as_pointer(); let mut code : usize = ( { std_hash_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_type_index__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ > = ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__find_82_class_std_type_index ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_type_index__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( found ).is_null() { ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if ( ( count != this .with(|__s| __s . bucket_count_ ) ) ) || ( ( this .with(|__s| __s . buckets_ .clone()) ).is_null() ) { this .with(|__s| __s . buckets_ .clone()) .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < count ) { 'for_body: { elem!(this .with(|__s| __s . buckets_ .clone()) , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ > = ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__new_69_struct_std_pair_const_class_std_type_index__class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___, __base))) , value) ) , ) } ) ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __new_69_const_struct_std_pair_const_class_std_type_index__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<std_type_index>, Value<Vec<i8>>) >>, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_69_struct_std___cpp2rust_mapped_class_std_type_index ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_type_index >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_69_struct_std_pair_const_class_std_type_index__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<std_type_index>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_69_struct_std_pair_const_class_std_type_index__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<std_type_index>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __insert_all_72_const_struct_std_pair_const_class_std_type_index__class_std_basic_string_char____ptr ( this: LvalueRef<Self> , mut first : Ptr< (Value<std_type_index>, Value<Vec<i8>>) > , mut last : Ptr< (Value<std_type_index>, Value<Vec<i8>>) > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
'loop_: while ({ (first ).clone() } != { (last ).clone() }) { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::insert_35 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) } ) ;
} ;
first . prefix_inc () ;
} } fn __find_82_class_std_type_index ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { __cpp2rust_copy_allocator_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} else { ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
libcc2rs::shared_static!(
    static small_29: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
libcc2rs::shared_static!(
    static primes_30: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        17_u32,
        19_u32,
        23_u32,
        29_u32,
        31_u32,
        37_u32,
        41_u32,
        43_u32,
        47_u32,
        53_u32,
        59_u32,
        61_u32,
        67_u32,
        71_u32,
        73_u32,
        79_u32,
        83_u32,
        89_u32,
        97_u32,
        103_u32,
        109_u32,
        113_u32,
        127_u32,
        137_u32,
        139_u32,
        149_u32,
        157_u32,
        167_u32,
        179_u32,
        193_u32,
        199_u32,
        211_u32,
        227_u32,
        241_u32,
        257_u32,
        277_u32,
        293_u32,
        313_u32,
        337_u32,
        359_u32,
        383_u32,
        409_u32,
        439_u32,
        467_u32,
        503_u32,
        541_u32,
        577_u32,
        619_u32,
        661_u32,
        709_u32,
        761_u32,
        823_u32,
        887_u32,
        953_u32,
        1031_u32,
        1109_u32,
        1193_u32,
        1289_u32,
        1381_u32,
        1493_u32,
        1613_u32,
        1741_u32,
        1879_u32,
        2029_u32,
        2179_u32,
        2357_u32,
        2549_u32,
        2753_u32,
        2971_u32,
        3209_u32,
        3469_u32,
        3739_u32,
        4027_u32,
        4349_u32,
        4703_u32,
        5087_u32,
        5503_u32,
        5953_u32,
        6427_u32,
        6949_u32,
        7517_u32,
        8123_u32,
        8783_u32,
        9497_u32,
        10273_u32,
        11113_u32,
        12011_u32,
        12983_u32,
        14033_u32,
        15173_u32,
        16411_u32,
        17749_u32,
        19183_u32,
        20753_u32,
        22447_u32,
        24281_u32,
        26267_u32,
        28411_u32,
        30727_u32,
        33223_u32,
        35933_u32,
        38873_u32,
        42043_u32,
        45481_u32,
        49201_u32,
        53201_u32,
        57557_u32,
        62233_u32,
        67307_u32,
        72817_u32,
        78779_u32,
        85229_u32,
        92203_u32,
        99733_u32,
        107897_u32,
        116731_u32,
        126271_u32,
        136607_u32,
        147793_u32,
        159871_u32,
        172933_u32,
        187091_u32,
        202409_u32,
        218971_u32,
        236897_u32,
        256279_u32,
        277261_u32,
        299951_u32,
        324503_u32,
        351061_u32,
        379787_u32,
        410857_u32,
        444487_u32,
        480881_u32,
        520241_u32,
        562841_u32,
        608903_u32,
        658753_u32,
        712697_u32,
        771049_u32,
        834181_u32,
        902483_u32,
        976369_u32,
        1056323_u32,
        1142821_u32,
        1236397_u32,
        1337629_u32,
        1447153_u32,
        1565659_u32,
        1693859_u32,
        1832561_u32,
        1982627_u32,
        2144977_u32,
        2320627_u32,
        2510653_u32,
        2716249_u32,
        2938679_u32,
        3179303_u32,
        3439651_u32,
        3721303_u32,
        4026031_u32,
        4355707_u32,
        4712381_u32,
        5098259_u32,
        5515729_u32,
        5967347_u32,
        6456007_u32,
        6984629_u32,
        7556579_u32,
        8175383_u32,
        8844859_u32,
        9569143_u32,
        10352717_u32,
        11200489_u32,
        12117689_u32,
        13109983_u32,
        14183539_u32,
        15345007_u32,
        16601593_u32,
        17961079_u32,
        19431899_u32,
        21023161_u32,
        22744717_u32,
        24607243_u32,
        26622317_u32,
        28802401_u32,
        31160981_u32,
        33712729_u32,
        36473443_u32,
        39460231_u32,
        42691603_u32,
        46187573_u32,
        49969847_u32,
        54061849_u32,
        58488943_u32,
        63278561_u32,
        68460391_u32,
        74066549_u32,
        80131819_u32,
        86693767_u32,
        93793069_u32,
        101473717_u32,
        109783337_u32,
        118773397_u32,
        128499677_u32,
        139022417_u32,
        150406843_u32,
        162723577_u32,
        176048909_u32,
        190465427_u32,
        206062531_u32,
        222936881_u32,
        241193053_u32,
        260944219_u32,
        282312799_u32,
        305431229_u32,
        330442829_u32,
        357502601_u32,
        386778277_u32,
        418451333_u32,
        452718089_u32,
        489790921_u32,
        529899637_u32,
        573292817_u32,
        620239453_u32,
        671030513_u32,
        725980837_u32,
        785430967_u32,
        849749479_u32,
        919334987_u32,
        994618837_u32,
        1076067617_u32,
        1164186217_u32,
        1259520799_u32,
        1362662261_u32,
        1474249943_u32,
        1594975441_u32,
        1725587117_u32,
        1866894511_u32,
    ])));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ , }
impl Upcast<std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_> for std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____ {  fn upcast(__p: Ptr< std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____ > ) -> Ptr< std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____> for std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_ > ) -> Ptr< std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____>(offset_of_field!(std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____, __base))) } }
impl std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____ { pub fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<std_type_index >, ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); let key = key.as_pointer(); let mut code : usize = ( { std_hash_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ > = ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__find_82_class_std_type_index ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_7: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));node = ( { temporary!(__tmp_7 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__new_69_struct_std___cpp2rust_mapped_class_std_type_index ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_7.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) } ;
( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , ) } ) ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub fn at_4 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_type_index >>, ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); let key = key.const_cast(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_type_index__std_basic_string_char___ > = ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::__find_82_class_std_type_index ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ;
;
;
if ( node ).is_null() { ( { throwing___throw_out_of_range_32 ( Ptr::<i8 >::from_string_literal(b"unordered_map::at" ) , ) } ) ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_13(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<std_type_index>, Value<Vec<i8>>)> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_type_index_ >>, __a3: LvalueRef<Const<std_equal_to_std_type_index_ >>, __a4: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)> >>, ) { let __a0 = __a0.as_pointer(); let __a2 = __a2.const_cast(); let __a3 = __a3.const_cast(); let __a4 = __a4.const_cast(); std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct B {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<B_VTable>,
}
pub struct B_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<B>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<B>),
    pub __destroy: fn(Ptr<B>),
}
impl B {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(__p.clone()));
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
    };
}
impl Polymorphic for B {
    fn dynamic_cast<__D: 'static>(__p: Ptr<B>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl B {
    fn delete_virtual(__p: Ptr<B>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl B {
    fn destroy_virtual(this: LvalueRef<B>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl B {
    pub fn self_(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return ({
            std_type_info::name(LvalueRef::bind(
                ({
                    type_info_of_0({
                        let __p: Ptr<B> = (this).clone();
                        if __p.is_null() {
                            Ptr::<i8>::null()
                        } else {
                            let __p = __p.clone();
                            __p.with(|__s| __s.__vptr).get().__type.name()
                        }
                    })
                })
                .const_cast(),
            ))
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
    }
}
impl Destructible for B {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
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
#[byte_size(8)]
pub struct D {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: B,
}
impl D {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<D>(offset_of_field!(D, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<D>(offset_of_field!(D, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<D>(offset_of_field!(D, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Upcast<B> for D {
    fn upcast(__p: Ptr<D>) -> Ptr<B> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<D> for B {
    fn downcast(__p: Ptr<B>) -> Ptr<D> {
        (__p).map_non_null(|__p| __p.derived_ptr::<D>(offset_of_field!(D, __base)))
    }
}
impl Polymorphic for D {
    fn dynamic_cast<__D: 'static>(__p: Ptr<D>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl D {
    fn delete_virtual(__p: Ptr<D>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl D {
    fn destroy_virtual(this: LvalueRef<D>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl D {
    pub fn constructor_1(this: Ptr<Self>) {
        B::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
        printf!(
            b"ctor %s\n",
            ({ B::self_(LvalueRef::bind(field_ptr!(this, __base)),) })
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.const_cast();
        B::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_pointer();
        B::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Other {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Other_VTable>,
    #[offset(8)]
    pub x: i32,
}
pub struct Other_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Other>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub f: fn(LvalueRef<Other>),
}
impl Other {
    const __VTABLE_0: Other_VTable = Other_VTable {
        __type: TypeInfo::of::<Other>(c"5Other"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Other>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        f: |__this| Other::f(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn f_virtual(this: LvalueRef<Other>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().f;
        __f(this)
    }
}
impl Polymorphic for Other {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Other>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Other {
    pub fn f(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Other::__VTABLE_0));
        field!(this, x).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Other>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Other::__VTABLE_0));
        field!(this, x).write(_a0.with(|__s| __s.x));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Other>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Other::__VTABLE_0));
        field!(this, x).write({ (*_a0.upgrade().deref()).x });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct M {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Other,
    #[offset(16)]
    #[byte_size(8)]
    pub __base_1: D,
}
impl M {
    const __VTABLE_0: Other_VTable = Other_VTable {
        __type: TypeInfo::of::<M>(c"1M"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<M>(offset_of_field!(M, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<M>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Other>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base_1), __base))
                        .clone(),
                ));
            }
            None
        },
        f: |__this| Other::f(LvalueRef::bind(__this.as_pointer())),
    };
    const __VTABLE_1: B_VTable = B_VTable {
        __type: TypeInfo::of::<M>(c"1M"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<D>(offset_of_field!(D, __base))
                .derived_ptr::<M>(offset_of_field!(M, __base_1));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<M>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Other>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base_1), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<D>(offset_of_field!(D, __base))
                .derived_ptr::<M>(offset_of_field!(M, __base_1));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<D>(offset_of_field!(D, __base))
                .derived_ptr::<M>(offset_of_field!(M, __base_1));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Upcast<Other> for M {
    fn upcast(__p: Ptr<M>) -> Ptr<Other> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<M> for Other {
    fn downcast(__p: Ptr<Other>) -> Ptr<M> {
        (__p).map_non_null(|__p| __p.derived_ptr::<M>(offset_of_field!(M, __base)))
    }
}
impl Upcast<D> for M {
    fn upcast(__p: Ptr<M>) -> Ptr<D> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<M> for D {
    fn downcast(__p: Ptr<D>) -> Ptr<M> {
        (__p).map_non_null(|__p| __p.derived_ptr::<M>(offset_of_field!(M, __base_1)))
    }
}
impl Upcast<B> for M {
    fn upcast(__p: Ptr<M>) -> Ptr<B> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base_1), __base))
    }
}
impl Downcast<M> for B {
    fn downcast(__p: Ptr<B>) -> Ptr<M> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<D>(offset_of_field!(D, __base))
                .derived_ptr::<M>(offset_of_field!(M, __base_1))
        })
    }
}
impl Polymorphic for M {
    fn dynamic_cast<__D: 'static>(__p: Ptr<M>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl M {
    fn delete_virtual(__p: Ptr<M>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base_1), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl M {
    fn destroy_virtual(this: LvalueRef<M>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base_1), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl M {
    pub fn constructor_1(this: Ptr<Self>) {
        Other::constructor_1(field_ptr!(this, __base));
        D::constructor_1(field_ptr!(this, __base_1));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&M::__VTABLE_0));
        field!(field!(field!(this, __base_1), __base), __vptr).write(VPtr::new(&M::__VTABLE_1));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<M>>) {
        let _a0 = _a0.const_cast();
        Other::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        D::constructor_3(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&M::__VTABLE_0));
        field!(field!(field!(this, __base_1), __base), __vptr).write(VPtr::new(&M::__VTABLE_1));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<M>) {
        let _a0 = _a0.as_pointer();
        Other::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        D::constructor_4(
            field_ptr!(this, __base_1),
            RvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&M::__VTABLE_0));
        field!(field!(field!(this, __base_1), __base), __vptr).write(VPtr::new(&M::__VTABLE_1));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Box_ns_E_ {}
pub type ns_E = i32;
pub const ns_E_A: ns_E = 0;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct ns_S {}
pub fn name_of_33() -> Ptr<i8> {
    return ({
        std_type_info::name(LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"3BoxIN2ns1EEE")) }).const_cast(),
        ))
    });
}
pub fn name_of_34() -> Ptr<i8> {
    return ({
        std_type_info::name(LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"PFicN2ns1SEE")) }).const_cast(),
        ))
    });
}
pub fn name_of_35() -> Ptr<i8> {
    return ({
        std_type_info::name(LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"A3_i")) }).const_cast(),
        ))
    });
}
pub fn name_of_36() -> Ptr<i8> {
    return ({
        std_type_info::name(LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"St6vectorIiSaIiEE")) }).const_cast(),
        ))
    });
}
libcc2rs::shared_static!(
    pub static calls_37: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn get_38(b: LvalueRef<B>) -> LvalueRef<B> {
    let b = b.as_pointer();
    (*calls_37.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind((b).clone());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(d, D::constructor_1());
    let b: Ptr<B> = field_ptr!(d.as_pointer(), __base);
    object!(m, M::constructor_1());
    let mut pm: Ptr<B> = (field_ptr!(field_ptr!(m.as_pointer(), __base_1), __base));
    object!(cd, D::constructor_1());
    printf!(
        b"%d %d\n",
        (({
            std_type_info::operator_eq(
                LvalueRef::bind(
                    ({
                        type_info_of_0({
                            let __p: Ptr<B> = (b).clone();
                            if __p.is_null() {
                                Ptr::<i8>::null()
                            } else {
                                let __p = __p.clone();
                                __p.with(|__s| __s.__vptr).get().__type.name()
                            }
                        })
                    })
                    .const_cast(),
                ),
                LvalueRef::bind(
                    ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"1D")) }).const_cast(),
                ),
            )
        }) as i32),
        (({
            std_type_info::operator_eq(
                LvalueRef::bind(
                    ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"i")) }).const_cast(),
                ),
                LvalueRef::bind(
                    ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"l")) }).const_cast(),
                ),
            )
        }) as i32)
    );
    printf!(
        b"%s %s %s %s\n",
        ({
            std_type_info::name(LvalueRef::bind(
                ({
                    type_info_of_0({
                        let __p: Ptr<B> = (pm).clone();
                        if __p.is_null() {
                            Ptr::<i8>::null()
                        } else {
                            let __p = __p.clone();
                            __p.with(|__s| __s.__vptr).get().__type.name()
                        }
                    })
                })
                .const_cast(),
            ))
        }),
        ({
            std_type_info::name(LvalueRef::bind(
                ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"P1B")) }).const_cast(),
            ))
        }),
        ({
            std_type_info::name(LvalueRef::bind(
                ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"i")) }).const_cast(),
            ))
        }),
        ({
            std_type_info::name(LvalueRef::bind(
                ({
                    type_info_of_0({
                        let __p: Ptr<D> = cd.as_pointer();
                        if __p.is_null() {
                            Ptr::<i8>::null()
                        } else {
                            let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                            __p.with(|__s| __s.__vptr).get().__type.name()
                        }
                    })
                })
                .const_cast(),
            ))
        })
    );
    printf!(
        b"%s %s %s\n",
        ({ name_of_33() }),
        ({ name_of_34() }),
        ({ name_of_35() })
    );
    printf!(
        b"%s %s\n",
        ({
            std_type_info::name(LvalueRef::bind(
                ({
                    type_info_of_0(Ptr::<i8>::from_string_literal(
                        b"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
                    ))
                })
                .const_cast(),
            ))
        }),
        ({ name_of_36() })
    );
    printf!(
        b"%d\n",
        (((({ type_info_of_0(Ptr::<i8>::from_string_literal(b"i"),) }).const_cast())
            == (({ type_info_of_0(Ptr::<i8>::from_string_literal(b"i"),) }).const_cast()))
            as i32)
    );
    ({
        type_info_of_0({
            let __p: Ptr<B> = ({ get_38(LvalueRef::bind((b).clone())) }).as_pointer();
            if __p.is_null() {
                Ptr::<i8>::null()
            } else {
                let __p = __p.clone();
                __p.with(|__s| __s.__vptr).get().__type.name()
            }
        })
    });
    ({
        std_type_info::name(LvalueRef::bind(
            ({
                type_info_of_0({
                    let __p: Ptr<B> = ({ get_38(LvalueRef::bind((b).clone())) }).as_pointer();
                    if __p.is_null() {
                        Ptr::<i8>::null()
                    } else {
                        let __p = __p.clone();
                        __p.with(|__s| __s.__vptr).get().__type.name()
                    }
                })
            })
            .const_cast(),
        ))
    });
    printf!(b"%d\n", calls_37.with(|rc| *rc.borrow()));
    ({
        std_type_info::name(LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"i")) }).const_cast(),
        ))
    });
    printf!(b"%d\n", calls_37.with(|rc| *rc.borrow()));
    printf!(
        b"%d %d\n",
        (({
            std_type_info::operator_ne(
                LvalueRef::bind(
                    ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"i")) }).const_cast(),
                ),
                LvalueRef::bind(
                    ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"c")) }).const_cast(),
                ),
            )
        }) as i32),
        (({
            std_type_info::before(
                LvalueRef::bind(
                    ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"i")) }).const_cast(),
                ),
                LvalueRef::bind(
                    ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"i")) }).const_cast(),
                ),
            )
        }) as i32)
    );
    printf!(
        b"%d\n",
        ((({
            std_type_info::hash_code(LvalueRef::bind(
                ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"i")) }).const_cast(),
            ))
        }) == ({
            std_type_info::hash_code(LvalueRef::bind(
                ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"i")) }).const_cast(),
            ))
        })) as i32)
    );
    object!(names, (std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____ ), |names| { temporary!(__tmp_9: Value<Box<[ (Value<std_type_index>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_8: Value<CxxInitializerList<(Value<std_type_index>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_10: Value<std_hash_std_type_index_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_11: Value<std_equal_to_std_type_index_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_12: Value<CxxAllocator<(Value<std_type_index>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____::constructor_13(names.clone(), ParameterObject::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_9 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new(({ let __v: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_type_index::constructor_1(__v.as_pointer(), LvalueRef::bind((( { type_info_of_0 ( Ptr::<i8 >::from_string_literal(b"i" ) , ) } ) ).const_cast() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"int" ) ).to_c_bytes(); __bytes.push(0); __bytes} )))) , (Rc::new(RefCell::new(({ let __v: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_type_index::constructor_1(__v.as_pointer(), LvalueRef::bind((( { type_info_of_0 ( Ptr::<i8 >::from_string_literal(b"1D" ) , ) } ) ).const_cast() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"D" ) ).to_c_bytes(); __bytes.push(0); __bytes} )))) , ] ) ))).decay() ), 2) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_10 = Rc::new(RefCell::new(<std_hash_std_type_index_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(<std_equal_to_std_type_index_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    {
        temporary!(__tmp_14: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match ((( { temporary!(__tmp_14, std_type_index::constructor_1(__tmp_14.as_pointer(), LvalueRef::bind((( { type_info_of_0 ( Ptr::<i8 >::from_string_literal(b"d" ) , ) } ) ).const_cast() )) ); std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____ :: operator_index_3 ( LvalueRef::bind(names .as_pointer() ) , RvalueRef ::bind ( __tmp_14.as_pointer() ) , ) } ) ).as_pointer() ,) { (__tmp_13,) => { {let __s = (Ptr::<i8 >::from_string_literal(b"double" ) ).to_c_bytes(); __tmp_13.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));} } }
    };
    {
        temporary!(__tmp_15: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%s %s %zu\n" , ((( { temporary!(__tmp_15, std_type_index::constructor_1(__tmp_15.as_pointer(), LvalueRef::bind((( { type_info_of_0 ( { let __p: Ptr< B >  = (b ).clone(); if __p.is_null() { Ptr::<i8>::null() } else { let __p = __p.clone(); __p.with(|__s| __s.__vptr).get().__type.name() } } , ) } ) ).const_cast() )) ); std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____ :: operator_index_3 ( LvalueRef::bind(names .as_pointer() ) , RvalueRef ::bind ( __tmp_15.as_pointer() ) , ) } ) ).as_pointer() .decay()) , ((( { temporary!(__tmp_16, std_type_index::constructor_1(__tmp_16.as_pointer(), LvalueRef::bind((( { type_info_of_0 ( Ptr::<i8 >::from_string_literal(b"d" ) , ) } ) ).const_cast() )) ); std_unordered_map_std_type_index__std_basic_string_char___std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char____::at_4 ( LvalueRef::bind(names .as_pointer() ) , LvalueRef ::bind ( __tmp_16.as_pointer() ) , ) } ) ).as_pointer() .decay()) , ( { std___cpp2rust_hash_table_std_type_index__std_pair_const_std_type_index__std_basic_string_char____std___cpp2rust_key_of_map_std_type_index__std_basic_string_char____std_hash_std_type_index___std_equal_to_std_type_index___std_allocator_std_pair_const_std_type_index__std_basic_string_char_____true_::size ( LvalueRef::bind(field_ptr!(names .as_pointer() , __base) ) , ) } ) )
    };
    object!(order, std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___::constructor_1());
    {
        temporary!(__tmp_17: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_17, std_type_index::constructor_1(__tmp_17.as_pointer(), LvalueRef::bind((( { type_info_of_0 ( Ptr::<i8 >::from_string_literal(b"i" ) , ) } ) ).const_cast() )) ); std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ :: operator_index_4 ( LvalueRef::bind(order .as_pointer() ) , RvalueRef ::bind ( __tmp_17.as_pointer() ) , ) } ) ).as_pointer() .write( 1 )
    };
    {
        temporary!(__tmp_18: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_18, std_type_index::constructor_1(__tmp_18.as_pointer(), LvalueRef::bind((( { type_info_of_0 ( Ptr::<i8 >::from_string_literal(b"i" ) , ) } ) ).const_cast() )) ); std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ :: operator_index_4 ( LvalueRef::bind(order .as_pointer() ) , RvalueRef ::bind ( __tmp_18.as_pointer() ) , ) } ) ).as_pointer() .with_mut(|__v| __v. postfix_inc ())
    };
    {
        temporary!(__tmp_19: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_19, std_type_index::constructor_1(__tmp_19.as_pointer(), LvalueRef::bind((( { type_info_of_0 ( Ptr::<i8 >::from_string_literal(b"c" ) , ) } ) ).const_cast() )) ); std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ :: operator_index_4 ( LvalueRef::bind(order .as_pointer() ) , RvalueRef ::bind ( __tmp_19.as_pointer() ) , ) } ) ).as_pointer() .write( 5 )
    };
    {
        temporary!(__tmp_20: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%zu %d\n" , ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__int___std___cpp2rust_key_of_map_std_type_index__int___std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int____true_::size ( LvalueRef::bind(field_ptr!(order .as_pointer() , __base) ) , ) } ) , ((( { temporary!(__tmp_20, std_type_index::constructor_1(__tmp_20.as_pointer(), LvalueRef::bind((( { type_info_of_0 ( Ptr::<i8 >::from_string_literal(b"i" ) , ) } ) ).const_cast() )) ); std_map_std_type_index__int__std_less_std_type_index___std_allocator_std_pair_const_std_type_index__int___ :: operator_index_4 ( LvalueRef::bind(order .as_pointer() ) , RvalueRef ::bind ( __tmp_20.as_pointer() ) , ) } ) ).as_pointer().read()) )
    };
    object!(a, (std_any), |a| {
        temporary!(__tmp_21: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_any::constructor_4_1(
            a.clone(),
            RvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(3.5_f64)))),
        )
    });
    printf!(
        b"%s %d\n",
        ({
            std_type_info::name(LvalueRef::bind(
                ({ std_any::type_(LvalueRef::bind(a.as_pointer())) }).const_cast(),
            ))
        }),
        (({
            std_type_info::operator_eq(
                LvalueRef::bind(({ std_any::type_(LvalueRef::bind(a.as_pointer())) }).const_cast()),
                LvalueRef::bind(
                    ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"d")) }).const_cast(),
                ),
            )
        }) as i32)
    );
    ({ std_any::reset(LvalueRef::bind(a.as_pointer())) });
    printf!(
        b"%s\n",
        ({
            std_type_info::name(LvalueRef::bind(
                ({ std_any::type_(LvalueRef::bind(a.as_pointer())) }).const_cast(),
            ))
        })
    );
    let mut null: Ptr<B> = Ptr::<B>::null();
    match ::libcc2rs::catch::<()>(&["St10bad_typeid"], || {
        printf!(
            b"%s\n",
            ({
                std_type_info::name(LvalueRef::bind(
                    ({
                        type_info_of_0({
                            let __p: Ptr<B> = (null).clone();
                            if __p.is_null() {
                                Ptr::<i8>::null()
                            } else {
                                let __p = __p.clone();
                                __p.with(|__s| __s.__vptr).get().__type.name()
                            }
                        })
                    })
                    .const_cast(),
                ))
            })
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_bad_typeid>>("St10bad_typeid") {
                let e: Ptr<std_bad_typeid> = (__thrown).clone();
                printf!(
                    b"%s\n",
                    ({ std_bad_typeid::what_virtual(LvalueRef::bind((e).clone()),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(up, (std_unique_ptr_B__std_default_delete_B__), |up| {
        temporary!(__tmp_22: Value<std_unique_ptr_M__std_default_delete_M__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_unique_ptr_B__std_default_delete_B__::constructor_7_1(
            up.clone(),
            RvalueRef::bind(temporary!(
                __tmp_22,
                ({ make_unique_27(__tmp_22.as_pointer(),) })
            )),
        )
    });
    printf!(
        b"%d\n",
        (({
            std_type_info::operator_eq(
                LvalueRef::bind(
                    ({
                        type_info_of_0({
                            let __p: Ptr<B> = ({
                                std_unique_ptr_B__std_default_delete_B__::operator_deref(
                                    LvalueRef::bind(up.as_pointer()),
                                )
                            })
                            .as_pointer();
                            if __p.is_null() {
                                Ptr::<i8>::null()
                            } else {
                                let __p = __p.clone();
                                __p.with(|__s| __s.__vptr).get().__type.name()
                            }
                        })
                    })
                    .const_cast(),
                ),
                LvalueRef::bind(
                    ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"1M")) }).const_cast(),
                ),
            )
        }) as i32)
    );
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_logic_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_logic_error {
    fn upcast(__p: Ptr<std_logic_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_logic_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
        })
    }
}
impl Polymorphic for std_logic_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_logic_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_logic_error {
    fn delete_virtual(__p: Ptr<std_logic_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, __what).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_out_of_range {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_out_of_range {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_out_of_range>(c"St12out_of_range"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_out_of_range {
    fn upcast(__p: Ptr<std_out_of_range>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_out_of_range> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_out_of_range> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base))
        })
    }
}
impl Upcast<std_exception> for std_out_of_range {
    fn upcast(__p: Ptr<std_out_of_range>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_out_of_range> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_out_of_range> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base))
        })
    }
}
impl Polymorphic for std_out_of_range {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_out_of_range>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_out_of_range {
    fn delete_virtual(__p: Ptr<std_out_of_range>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    fn destroy_virtual(this: LvalueRef<std_out_of_range>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_out_of_range {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_logic_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_logic_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_out_of_range>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
}
pub fn type_info_of_0(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        ({ throwing___throw_bad_typeid_41() });
    }
    {
        let mut node: Ptr<Node_39> = (*first_40.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_39 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_40.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_40.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_40.with(Value::clone).borrow()), info));
}
pub fn throwing___throw_out_of_range_32(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_out_of_range as ZeroInitialization>::zero_init());
            std_out_of_range::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::out_of_range",
        [
            ("St12out_of_range", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_typeid_41() {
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_39 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_39>,
}
libcc2rs::shared_static!(
    static first_40: Value<Ptr<Node_39>> = Rc::new(RefCell::new(Ptr::<Node_39>::null()));
);
impl Swappable
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    type IndirectionResult = LvalueRef<(Value<std_type_index>, Value<Vec<i8>>)>;
    fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<std_type_index>, Value<Vec<i8>>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_
{
    type IndirectionResult = LvalueRef<(Value<std_type_index>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<std_type_index>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_type_index {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for std_type_index {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_type_index_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_type_index_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_type_index {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_std_type_index__std_basic_string_char____false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl MoveAssignable for std_unique_ptr_B__std_default_delete_B__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_B__std_default_delete_B__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_M__std_default_delete_M__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_M__std_default_delete_M__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = calls_37.with(|_| ());
}
