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
pub struct std_bad_cast {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_cast {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_cast>(c"St8bad_cast"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_cast>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_cast::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_cast>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_cast {
    fn delete_virtual(__p: Ptr<std_bad_cast>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_cast {
    fn destroy_virtual(this: LvalueRef<std_bad_cast>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_cast {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_cast");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_cast>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_cast>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_experimental_bad_any_cast {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_bad_cast,
}
impl std_experimental_bad_any_cast {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_experimental_bad_any_cast>(
            c"NSt12experimental15fundamentals_v112bad_any_castE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base))
                .derived_ptr::<std_experimental_bad_any_cast>(offset_of_field!(
                    std_experimental_bad_any_cast,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_experimental_bad_any_cast>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_cast>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base))
                .derived_ptr::<std_experimental_bad_any_cast>(offset_of_field!(
                    std_experimental_bad_any_cast,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base))
                .derived_ptr::<std_experimental_bad_any_cast>(offset_of_field!(
                    std_experimental_bad_any_cast,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_experimental_bad_any_cast::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base))
                    .derived_ptr::<std_experimental_bad_any_cast>(offset_of_field!(
                        std_experimental_bad_any_cast,
                        __base
                    )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_experimental_bad_any_cast>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ))
    }
}
impl std_experimental_bad_any_cast {
    fn delete_virtual(__p: Ptr<std_experimental_bad_any_cast>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_experimental_bad_any_cast {
    fn destroy_virtual(this: LvalueRef<std_experimental_bad_any_cast>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_experimental_bad_any_cast {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"bad any_cast");
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_bad_cast::constructor_1(field_ptr!(this, __base));
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_experimental_bad_any_cast::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_experimental_bad_any_cast>>) {
        let _a0 = _a0.const_cast();
        std_bad_cast::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_experimental_bad_any_cast::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_experimental_bad_any_cast>) {
        let _a0 = _a0.as_pointer();
        std_bad_cast::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_experimental_bad_any_cast::__VTABLE_0));
    }
}
pub fn __throw_bad_any_cast_0() {
    ::libcc2rs::throw(
        {
            let __p =
                Ptr::alloc(<std_experimental_bad_any_cast as ZeroInitialization>::zero_init());
            std_experimental_bad_any_cast::constructor_1(__p.clone());
            __p
        },
        "bad_any_cast",
        [
            ("NSt12experimental15fundamentals_v112bad_any_castE", |__p| {
                Box::new(__p)
            }),
            ("St8bad_cast", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
impl std_experimental_any {
    pub fn constructor_4_1(this: Ptr<Self>, value_: RvalueRef<i32>) {
        let value_ = value_.as_pointer();
        field!(this, _M_manager).write(FnPtr::<
            fn(std_experimental_any__Op, Ptr<std_experimental_any>, Ptr<std_experimental_any__Arg>),
        >::new(
            std_experimental_any__Manager_internal_int_::_S_manage
        ));
        field!(this, _M_storage).write(<std_experimental_any__Storage>::default());
        {
            std_experimental_any__Manager_internal_int_::_S_create_2_int(
                LvalueRef::bind(field_ptr!(this, _M_storage)),
                RvalueRef::bind((value_).clone()),
            )
        };
        const _: () = assert!(true, "is_copy_constructible<_Tp>::value");;
    }
}
pub type std_experimental_any__Op = u32;
pub const std_experimental_any__Op__Op_access: std_experimental_any__Op = 0;
pub const std_experimental_any__Op__Op_get_type_info: std_experimental_any__Op = 1;
pub const std_experimental_any__Op__Op_clone: std_experimental_any__Op = 2;
pub const std_experimental_any__Op__Op_destroy: std_experimental_any__Op = 3;
pub const std_experimental_any__Op__Op_xfer: std_experimental_any__Op = 4;
pub fn __any_caster_2(mut any_: Ptr<std_experimental_any>) -> AnyPtr {
    if ({ field!(any_, _M_manager).cloned() } == {
        FnPtr::<
            fn(std_experimental_any__Op, Ptr<std_experimental_any>, Ptr<std_experimental_any__Arg>),
        >::new(std_experimental_any__Manager_internal_int_::_S_manage)
    }) || ({
        std_type_info::operator_eq(
            LvalueRef::bind(
                ({ std_experimental_any::type_(LvalueRef::bind((any_).clone())) }).const_cast(),
            ),
            LvalueRef::bind(
                ({ type_info_of_3(Ptr::<i8>::from_string_literal(b"i")) }).const_cast(),
            ),
        )
    }) {
        let arg_: Value<std_experimental_any__Arg> =
            Rc::new(RefCell::new(<std_experimental_any__Arg>::default()));
        {
            field!(any_, _M_manager).cloned().call(
                std_experimental_any__Op__Op_access,
                (any_).clone(),
                arg_.as_pointer(),
            )
        };
        return std_experimental_any__Arg::_M_obj(arg_.as_pointer()).read();
    }
    return AnyPtr::default();
}
#[derive(TypeTraits, VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct std_experimental_any__Storage {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl std_experimental_any__Storage {
    pub fn _M_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
    pub fn _M_buffer(this: Ptr<Self>) -> Ptr<std_aligned_storage_8__8__type> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_experimental_any__Manager_internal_std_experimental_any__Op_ {}
impl std_experimental_any__Manager_internal_std_experimental_any__Op_ {
    pub fn _S_manage(
        mut _a0: std_experimental_any__Op,
        mut _a1: Ptr<std_experimental_any>,
        mut _a2: Ptr<std_experimental_any__Arg>,
    ) {
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_experimental_any__Manager_internal_int_ {}
impl std_experimental_any__Manager_internal_int_ {
    pub fn _S_manage(
        mut which_: std_experimental_any__Op,
        mut any_: Ptr<std_experimental_any>,
        mut arg_: Ptr<std_experimental_any__Arg>,
    ) {
        let mut ptr_: Ptr<i32> =
            (std_experimental_any__Storage::_M_buffer(field_ptr!(any_, _M_storage)))
                .reinterpret_cast::<i32>();
        'switch: {
            match { which_ as i32 } {
                __v if __v == (std_experimental_any__Op__Op_access as i32) => {
                    std_experimental_any__Arg::_M_obj(arg_.clone()).write((ptr_).to_any());
                    break 'switch;
                }
                __v if __v == (std_experimental_any__Op__Op_get_type_info as i32) => {
                    let __rhs =
                        ({ type_info_of_3(Ptr::<i8>::from_string_literal(b"i")) }).const_cast();
                    std_experimental_any__Arg::_M_typeinfo(arg_.clone()).write(__rhs);
                    break 'switch;
                }
                __v if __v == (std_experimental_any__Op__Op_clone as i32) => {
                    {
                        let __p = ((std_experimental_any__Storage::_M_buffer(field_ptr!(
                            std_experimental_any__Arg::_M_any(arg_.clone()).read(),
                            _M_storage
                        )))
                        .to_any())
                        .reinterpret_cast::<i32>();
                        (__p.clone()).write(ptr_.read());
                        __p
                    };
                    field!(
                        std_experimental_any__Arg::_M_any(arg_.clone()).read(),
                        _M_manager
                    )
                    .write(field!(any_, _M_manager).cloned());
                    break 'switch;
                }
                __v if __v == (std_experimental_any__Op__Op_destroy as i32) => {
                    break 'switch;
                }
                __v if __v == (std_experimental_any__Op__Op_xfer as i32) => {
                    {
                        let __p = ((std_experimental_any__Storage::_M_buffer(field_ptr!(
                            std_experimental_any__Arg::_M_any(arg_.clone()).read(),
                            _M_storage
                        )))
                        .to_any())
                        .reinterpret_cast::<i32>();
                        (__p.clone()).write(ptr_.read());
                        __p
                    };
                    field!(
                        std_experimental_any__Arg::_M_any(arg_.clone()).read(),
                        _M_manager
                    )
                    .write(field!(any_, _M_manager).cloned());
                    field!(any_, _M_manager).write(FnPtr::<
                        fn(
                            std_experimental_any__Op,
                            Ptr<std_experimental_any>,
                            Ptr<std_experimental_any__Arg>,
                        ),
                    >::null());
                    break 'switch;
                }
                _ => {}
            }
        };
    }
    pub fn _S_create_2_int(
        storage_: LvalueRef<std_experimental_any__Storage>,
        value_: RvalueRef<i32>,
    ) {
        let storage_ = storage_.as_pointer();
        let value_ = value_.as_pointer();
        let mut addr_: AnyPtr =
            (std_experimental_any__Storage::_M_buffer(storage_.clone())).to_any();
        {
            let __p = (addr_).reinterpret_cast::<i32>();
            (__p.clone()).write(value_.read());
            __p
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_experimental_any__Manager_external_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct std_experimental_any__Arg {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl std_experimental_any__Arg {
    pub fn _M_obj(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
    pub fn _M_typeinfo(this: Ptr<Self>) -> Ptr<Ptr<std_type_info>> {
        this.reinterpret_cast()
    }
    pub fn _M_any(this: Ptr<Self>) -> Ptr<Ptr<std_experimental_any>> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_experimental_any {
    #[offset(0)]
    #[byte_size(8)]
    _M_manager: FnPtr<
        fn(std_experimental_any__Op, Ptr<std_experimental_any>, Ptr<std_experimental_any__Arg>),
    >,
    #[offset(8)]
    #[byte_size(8)]
    _M_storage: std_experimental_any__Storage,
}
impl std_experimental_any {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, other_: LvalueRef<Const<std_experimental_any>>) {
        let other_ = other_.const_cast();
        field!(this, _M_manager).write(FnPtr::<
            fn(std_experimental_any__Op, Ptr<std_experimental_any>, Ptr<std_experimental_any__Arg>),
        >::null());
        field!(this, _M_storage).write(<std_experimental_any__Storage>::default());
        if { std_experimental_any::empty(LvalueRef::bind((other_).clone())) } {
            field!(this, _M_manager).write(FnPtr::<
                fn(
                    std_experimental_any__Op,
                    Ptr<std_experimental_any>,
                    Ptr<std_experimental_any__Arg>,
                ),
            >::null());
        } else {
            let arg_: Value<std_experimental_any__Arg> =
                Rc::new(RefCell::new(<std_experimental_any__Arg>::default()));
            std_experimental_any__Arg::_M_any(arg_.as_pointer()).write((this).clone());
            {
                field!(other_, _M_manager).cloned().call(
                    std_experimental_any__Op__Op_clone,
                    (other_).clone(),
                    arg_.as_pointer(),
                )
            };
        }
    }
    pub fn constructor_3(this: Ptr<Self>, other_: RvalueRef<std_experimental_any>) {
        let other_ = other_.as_pointer();
        field!(this, _M_manager).write(FnPtr::<
            fn(std_experimental_any__Op, Ptr<std_experimental_any>, Ptr<std_experimental_any__Arg>),
        >::null());
        field!(this, _M_storage).write(<std_experimental_any__Storage>::default());
        if { std_experimental_any::empty(LvalueRef::bind((other_).clone())) } {
            field!(this, _M_manager).write(FnPtr::<
                fn(
                    std_experimental_any__Op,
                    Ptr<std_experimental_any>,
                    Ptr<std_experimental_any__Arg>,
                ),
            >::null());
        } else {
            let arg_: Value<std_experimental_any__Arg> =
                Rc::new(RefCell::new(<std_experimental_any__Arg>::default()));
            std_experimental_any__Arg::_M_any(arg_.as_pointer()).write((this).clone());
            {
                field!(other_, _M_manager).cloned().call(
                    std_experimental_any__Op__Op_xfer,
                    (other_).clone(),
                    arg_.as_pointer(),
                )
            };
        }
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !({ std_experimental_any::empty(LvalueRef::bind(this.clone())) }) {
            {
                field!(this, _M_manager).cloned().call(
                    std_experimental_any__Op__Op_destroy,
                    (this).clone(),
                    Ptr::<std_experimental_any__Arg>::null(),
                )
            };
            field!(this, _M_manager).write(FnPtr::<
                fn(
                    std_experimental_any__Op,
                    Ptr<std_experimental_any>,
                    Ptr<std_experimental_any__Arg>,
                ),
            >::null());
        }
    }
    pub fn swap(this: LvalueRef<Self>, rhs_: LvalueRef<std_experimental_any>) {
        let this = this.as_pointer();
        let rhs_ = rhs_.as_pointer();
        if ({ std_experimental_any::empty(LvalueRef::bind(this.clone())) })
            && ({ std_experimental_any::empty(LvalueRef::bind((rhs_).clone())) })
        {
            return;
        }
        if (!({ std_experimental_any::empty(LvalueRef::bind(this.clone())) }))
            && (!({ std_experimental_any::empty(LvalueRef::bind((rhs_).clone())) }))
        {
            if this == (rhs_) {
                return;
            }
            let tmp_: Value<std_experimental_any> =
                Rc::new(RefCell::new(<std_experimental_any>::default()));
            let _dtor_tmp_ = DestroyGuard::new(&tmp_);
            let arg_: Value<std_experimental_any__Arg> =
                Rc::new(RefCell::new(<std_experimental_any__Arg>::default()));
            std_experimental_any__Arg::_M_any(arg_.as_pointer()).write(tmp_.as_pointer());
            {
                field!(rhs_, _M_manager).cloned().call(
                    std_experimental_any__Op__Op_xfer,
                    (rhs_).clone(),
                    arg_.as_pointer(),
                )
            };
            std_experimental_any__Arg::_M_any(arg_.as_pointer()).write((rhs_).clone());
            {
                field!(this, _M_manager).cloned().call(
                    std_experimental_any__Op__Op_xfer,
                    (this).clone(),
                    arg_.as_pointer(),
                )
            };
            std_experimental_any__Arg::_M_any(arg_.as_pointer()).write((this).clone());
            {
                { (*tmp_.borrow())._M_manager.clone() }.call(
                    std_experimental_any__Op__Op_xfer,
                    tmp_.as_pointer(),
                    arg_.as_pointer(),
                )
            };
        } else {
            let mut empty_: Ptr<std_experimental_any> =
                if { std_experimental_any::empty(LvalueRef::bind(this.clone())) } {
                    (this).clone()
                } else {
                    (rhs_).clone()
                };
            let mut full_: Ptr<std_experimental_any> =
                if { std_experimental_any::empty(LvalueRef::bind(this.clone())) } {
                    (rhs_).clone()
                } else {
                    (this).clone()
                };
            let arg_: Value<std_experimental_any__Arg> =
                Rc::new(RefCell::new(<std_experimental_any__Arg>::default()));
            std_experimental_any__Arg::_M_any(arg_.as_pointer()).write((empty_).clone());
            {
                field!(full_, _M_manager).cloned().call(
                    std_experimental_any__Op__Op_xfer,
                    (full_).clone(),
                    arg_.as_pointer(),
                )
            };
        }
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(this, _M_manager).cloned()).is_null();
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        if { std_experimental_any::empty(LvalueRef::bind(this.clone())) } {
            return LvalueRef::bind(
                ({ type_info_of_3(Ptr::<i8>::from_string_literal(b"v")) }).const_cast(),
            );
        }
        let arg_: Value<std_experimental_any__Arg> =
            Rc::new(RefCell::new(<std_experimental_any__Arg>::default()));
        {
            field!(this, _M_manager).cloned().call(
                std_experimental_any__Op__Op_get_type_info,
                (this).clone(),
                arg_.as_pointer(),
            )
        };
        return LvalueRef::bind(std_experimental_any__Arg::_M_typeinfo(arg_.as_pointer()).read());
    }
    pub fn __is_valid_cast_14_int() -> bool {
        return true;
    }
}
impl Destructible for std_experimental_any {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_experimental_any::clear(LvalueRef::bind(this.clone()))
        };
    }
}
impl CopyAssignable for std_experimental_any {
    fn copy_assign(
        this: LvalueRef<Self>,
        rhs_: LvalueRef<Const<std_experimental_any>>,
    ) -> LvalueRef<std_experimental_any> {
        let this = this.as_pointer();
        let rhs_ = rhs_.const_cast();
        {
            temporary!(__tmp_0: Value<std_experimental_any > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_0,
                    std_experimental_any::constructor_2(
                        __tmp_0.as_pointer(),
                        LvalueRef::bind((rhs_).clone())
                    )
                );
                assign!(*this = RvalueRef(__tmp_0))
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_experimental_any {
    fn move_assign(
        this: LvalueRef<Self>,
        rhs_: RvalueRef<std_experimental_any>,
    ) -> LvalueRef<std_experimental_any> {
        let this = this.as_pointer();
        let rhs_ = rhs_.as_pointer();
        if { std_experimental_any::empty(LvalueRef::bind((rhs_).clone())) } {
            {
                std_experimental_any::clear(LvalueRef::bind(this.clone()))
            };
        } else if this != (rhs_) {
            {
                std_experimental_any::clear(LvalueRef::bind(this.clone()))
            };
            let arg_: Value<std_experimental_any__Arg> =
                Rc::new(RefCell::new(<std_experimental_any__Arg>::default()));
            std_experimental_any__Arg::_M_any(arg_.as_pointer()).write((this).clone());
            {
                field!(rhs_, _M_manager).cloned().call(
                    std_experimental_any__Op__Op_xfer,
                    (rhs_).clone(),
                    arg_.as_pointer(),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_experimental_any {
    fn default() -> Self {
        {
            std_experimental_any {
                _M_manager: FnPtr::<
                    fn(
                        std_experimental_any__Op,
                        Ptr<std_experimental_any>,
                        Ptr<std_experimental_any__Arg>,
                    ),
                >::null(),
                _M_storage: <std_experimental_any__Storage>::default(),
            }
        }
    }
}
pub fn any_cast_4(any_: LvalueRef<std_experimental_any>) -> i32 {
    let any_ = any_.as_pointer();
    const _: () = assert!(true, "any::__is_valid_cast<_ValueType>()");;
    let mut p_: Ptr<i32> = { any_cast_5((any_).clone()) };
    if !(p_).is_null() {
        return p_.read();
    }
    ({ __throw_bad_any_cast_0() });
    panic!("ub: non-void function does not return a value")
}
pub fn any_cast_5(mut any_: Ptr<std_experimental_any>) -> Ptr<i32> {
    if !(any_).is_null() {
        return ({ __any_caster_2(any_) }).reinterpret_cast::<i32>();
    }
    return Ptr::<i32>::null();
}
thread_local!(
    pub static in_place_index_6: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
thread_local!(
    pub static allocator_arg_7: Value<std_allocator_arg_t> =
        Rc::new(RefCell::new(<std_allocator_arg_t>::default()));
);
impl std___cpp2rust_tuple_elements_0__std_experimental_any__int_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        mut tag: std_allocator_arg_t,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std___cpp2rust_tuple_elements_1__int_::constructor_3_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((allocator).clone()),
        );
        {
            std___cpp2rust_tuple_element_std_experimental_any_::make_1_class_std_allocator_int_(
                field_ptr!(this, element),
                LvalueRef::bind((allocator).clone()),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_tuple_elements_0__std_experimental_any__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(8)]
    #[byte_size(16)]
    pub element: std_experimental_any,
}
impl std___cpp2rust_tuple_elements_0__std_experimental_any__int_ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_experimental_any__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(field!(_a0, __base).read());
        std_experimental_any::constructor_2(
            field_ptr!(this, element),
            LvalueRef::bind(field_ptr!(_a0, element)),
        );
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_experimental_any__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        std_experimental_any::constructor_3(
            field_ptr!(this, element),
            RvalueRef::bind(field_ptr!(_a0, element)),
        );
    }
}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write({
            std___cpp2rust_tuple_element_int_::make_1_class_std_allocator_int_(LvalueRef::bind(
                (allocator).clone(),
            ))
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_2_ {}
impl std___cpp2rust_tuple_elements_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_2_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_element_int_ {}
impl std___cpp2rust_tuple_element_int_ {
    pub fn make_1_class_std_allocator_int_(allocator: LvalueRef<Const<CxxAllocator<i32>>>) -> i32 {
        let allocator = allocator.const_cast();
        {
            return 0_i32;
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_element_std_experimental_any_ {}
impl std___cpp2rust_tuple_element_std_experimental_any_ {
    pub fn make_1_class_std_allocator_int_(
        __return: Ptr<std_experimental_any>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        {
            __return.write(<std_experimental_any>::default());
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub fn __cpp2rust_element_8(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_experimental_any__int_>,
) -> LvalueRef<std_experimental_any> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_9(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
impl std_tuple_std_experimental_any__int_ {
    pub fn constructor_10_1(
        this: Ptr<Self>,
        mut tag: std_allocator_arg_t,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std___cpp2rust_tuple_elements_0__std_experimental_any__int_::constructor_3_1(
            field_ptr!(this, __elements),
            tag,
            LvalueRef::bind((allocator).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_std_experimental_any__int__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_tuple_std_experimental_any__int_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __elements: std___cpp2rust_tuple_elements_0__std_experimental_any__int_,
}
impl std_tuple_std_experimental_any__int_ {
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_tuple_std_experimental_any__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tuple_elements_0__std_experimental_any__int_::constructor_6(
            field_ptr!(this, __elements),
            LvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_tuple_std_experimental_any__int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__std_experimental_any__int_::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
}
pub fn get_10(
    t: LvalueRef<std_tuple_std_experimental_any__int_>,
) -> LvalueRef<std_experimental_any> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_8(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_11(t: LvalueRef<std_tuple_std_experimental_any__int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_9(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct W {
    #[offset(0)]
    #[byte_size(16)]
    pub a: std_experimental_any,
}
impl W {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W>>) {
        let _a0 = _a0.const_cast();
        std_experimental_any::constructor_2(
            field_ptr!(this, a),
            LvalueRef::bind(field_ptr!(_a0, a)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_pointer();
        std_experimental_any::constructor_3(
            field_ptr!(this, a),
            RvalueRef::bind(field_ptr!(_a0, a)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W {
    fn default() -> Self {
        {
            W {
                a: <std_experimental_any>::default(),
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<std_experimental_any> = Rc::new(RefCell::new(<std_experimental_any>::default()));
    let _dtor_a = DestroyGuard::new(&a);
    object!(b, std_experimental_any, |b| {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_experimental_any::constructor_4_1(
            b.clone(),
            RvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(4)))),
        )
    });
    {
        match (
            match (
                {
                    let mut __tmp_4 =
                        { { std_experimental_any::empty(LvalueRef::bind(a.as_pointer())) } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_4));
                    libcc2rs::cout()
                },
                { { std_experimental_any::empty(LvalueRef::bind(b.as_pointer())) } },
            ) {
                (__tmp_3, mut __tmp_5) => {
                    __tmp_3.with_mut(|__v: &mut Stream| __v.put(__tmp_5));
                    (__tmp_3).clone()
                }
            },
            { { any_cast_4(LvalueRef::bind(b.as_pointer())) } },
        ) {
            (__tmp_2, mut __tmp_6) => {
                __tmp_2.with_mut(|__v: &mut Stream| __v.put(__tmp_6));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(t, std_tuple_std_experimental_any__int_, |t| {
        temporary!(__tmp_7: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_tuple_std_experimental_any__int_::constructor_10_1(
            t.clone(),
            allocator_arg_7.with(|rc| *rc.borrow()),
            LvalueRef::bind(temporary!(
                __tmp_7 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    {
        match (
            {
                let mut __tmp_9 = {
                    {
                        std_experimental_any::empty(LvalueRef::bind(
                            ({ get_10(LvalueRef::bind(t.as_pointer())) }).as_pointer(),
                        ))
                    }
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_9));
                libcc2rs::cout()
            },
            {
                ({ get_11(LvalueRef::bind(t.as_pointer())) })
                    .as_pointer()
                    .read()
            },
        ) {
            (__tmp_8, mut __tmp_10) => {
                __tmp_8.with_mut(|__v: &mut Stream| __v.put(__tmp_10));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
}
pub fn type_info_of_3(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_12> = (*first_13.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_12 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_13.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_13.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_13.with(Value::clone).borrow(), info));
}
pub fn integral_constant_convert_14(_a0: LvalueRef<Const<TrueType>>) -> bool {
    let _a0 = _a0.const_cast();
    return true;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_12 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_12>,
}
thread_local!(
    static first_13: Value<Ptr<Node_12>> = Rc::new(RefCell::new(Ptr::<Node_12>::null()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_1 {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct std_aligned_storage_8__8__type {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl std_aligned_storage_8__8__type {
    pub fn __data(this: Ptr<Self>) -> Ptr<u8> {
        this.reinterpret_cast()
    }
    pub fn __align(this: Ptr<Self>) -> Ptr<anon_1> {
        this.reinterpret_cast()
    }
}
libcc2rs::foreign_struct!(std_aligned_storage_8__8__type);
libcc2rs::foreign_struct!(anon_1);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___and__std_is_same_int__int___std_is_copy_constructible_int__ {}
libcc2rs::foreign_struct!(std___and__std_is_same_int__int___std_is_copy_constructible_int__);
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
impl CopyAssignable for std_tuple_std_experimental_any__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_experimental_any__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std_experimental_any__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_experimental_any__int_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_6.with(|_| ());
    let _ = allocator_arg_7.with(|_| ());
}
