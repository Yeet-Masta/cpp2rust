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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_exception {
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_exception, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_exception),
    pub __destroy: unsafe fn(*mut std_exception),
    pub what: unsafe fn(LvalueRef<Const<std_exception>>) -> *const libc::c_char,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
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
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind(__this.as_ptr() as *const std_exception))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_ptr() as *mut std_exception;
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.as_ptr() as *const std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_exception;
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_type_info;
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0);
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_type_info;
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while ((*c) as i32) != (0) {
                'for_body: {
                    hash = (((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0);
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0);
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return (((*a) as u8) as i32) - (((*b) as u8) as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_cast {
    pub __base: std_exception,
}
impl std_bad_cast {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_cast>(c"St8bad_cast"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_cast>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_cast::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_cast,
                __base
            ) as *const std_bad_cast))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_cast>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_cast,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_cast {
    unsafe fn delete_virtual(__p: *mut std_bad_cast) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_cast {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_cast>) {
        let __p = this.as_ptr() as *mut std_bad_cast;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_cast {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_cast;
        return c"std::bad_cast".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_cast>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_cast;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_cast>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_cast;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_experimental_bad_any_cast {
    pub __base: std_bad_cast,
}
impl std_experimental_bad_any_cast {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_experimental_bad_any_cast>(
            c"NSt12experimental15fundamentals_v112bad_any_castE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_experimental_bad_any_cast, __base.__base)
                as *mut std_experimental_bad_any_cast;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_experimental_bad_any_cast>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_cast>() {
                return (base_ptr!(__p, __base) as *mut std_bad_cast).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_experimental_bad_any_cast, __base.__base)
                as *mut std_experimental_bad_any_cast;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_experimental_bad_any_cast, __base.__base)
                as *mut std_experimental_bad_any_cast;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_experimental_bad_any_cast::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_experimental_bad_any_cast,
                __base.__base
            )
                as *const std_experimental_bad_any_cast))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_experimental_bad_any_cast>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_experimental_bad_any_cast,
            __base.__base
        ) as *const std_exception))
    }
}
impl std_experimental_bad_any_cast {
    unsafe fn delete_virtual(__p: *mut std_experimental_bad_any_cast) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_experimental_bad_any_cast {
    unsafe fn destroy_virtual(this: LvalueRef<std_experimental_bad_any_cast>) {
        let __p = this.as_ptr() as *mut std_experimental_bad_any_cast;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_experimental_bad_any_cast {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_experimental_bad_any_cast;
        return c"bad any_cast".as_ptr();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_bad_cast::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_experimental_bad_any_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_experimental_bad_any_cast>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_experimental_bad_any_cast;
        std_bad_cast::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_experimental_bad_any_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_experimental_bad_any_cast>) {
        let _a0 = _a0.as_ptr() as *mut std_experimental_bad_any_cast;
        std_bad_cast::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_experimental_bad_any_cast::__VTABLE_0));
    }
}
pub unsafe fn __throw_bad_any_cast_0() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_experimental_bad_any_cast =
                Box::leak(Box::new(<std_experimental_bad_any_cast>::zero_init()));
            std_experimental_bad_any_cast::constructor_1(__p);
            __p
        },
        "bad_any_cast",
        [
            ("NSt12experimental15fundamentals_v112bad_any_castE", |__p| {
                Box::new(__p)
            }),
            ("St8bad_cast", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_bad_cast)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
impl std_experimental_any {
    pub unsafe fn constructor_4_1(this: *mut Self, value_: RvalueRef<i32>) {
        let value_ = value_.as_ptr() as *mut i32;
        (&raw mut (*this)._M_manager).write(Some(
            std_experimental_any__Manager_internal_int_::_S_manage
                as unsafe fn(
                    std_experimental_any__Op,
                    *const std_experimental_any,
                    *mut std_experimental_any__Arg,
                ),
        ));
        (&raw mut (*this)._M_storage).write(<std_experimental_any__Storage>::default());
        std_experimental_any__Manager_internal_int_::_S_create_2_int(
            LvalueRef::bind(&mut (*this)._M_storage),
            RvalueRef::bind(value_),
        );
        const _: () = assert!(true, "is_copy_constructible<_Tp>::value");;
    }
}
pub type std_experimental_any__Op = u32;
pub const std_experimental_any__Op__Op_access: std_experimental_any__Op = 0;
pub const std_experimental_any__Op__Op_get_type_info: std_experimental_any__Op = 1;
pub const std_experimental_any__Op__Op_clone: std_experimental_any__Op = 2;
pub const std_experimental_any__Op__Op_destroy: std_experimental_any__Op = 3;
pub const std_experimental_any__Op__Op_xfer: std_experimental_any__Op = 4;
pub unsafe fn __any_caster_2(mut any_: *const std_experimental_any) -> *mut ::libc::c_void {
    if (((*any_)._M_manager)
        == (Some(
            std_experimental_any__Manager_internal_int_::_S_manage
                as unsafe fn(
                    std_experimental_any__Op,
                    *const std_experimental_any,
                    *mut std_experimental_any__Arg,
                ),
        )))
        || (std_type_info::operator_eq(
            LvalueRef::bind(
                &raw const (*((std_experimental_any::type_(LvalueRef::bind(&raw const (*any_))))
                    .as_ptr() as *const std_type_info)),
            ),
            LvalueRef::bind((type_info_of_3(c"i".as_ptr())).as_ptr() as *const std_type_info),
        ))
    {
        let mut arg_: std_experimental_any__Arg = <std_experimental_any__Arg>::default();
        {
            let _arg1: *const std_experimental_any = any_;
            ((*any_)._M_manager).unwrap()(
                std_experimental_any__Op__Op_access,
                _arg1,
                &mut arg_ as *mut std_experimental_any__Arg,
            )
        };
        return arg_._M_obj;
    }
    return std::ptr::null_mut();
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std_experimental_any__Storage {
    pub _M_ptr: *mut ::libc::c_void,
    pub _M_buffer: std_aligned_storage_8__8__type,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_experimental_any__Manager_internal_std_experimental_any__Op_ {
    __empty: EmptyObject,
}
impl std_experimental_any__Manager_internal_std_experimental_any__Op_ {
    pub unsafe fn _S_manage(
        mut _a0: std_experimental_any__Op,
        mut _a1: *const std_experimental_any,
        mut _a2: *mut std_experimental_any__Arg,
    ) {
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_experimental_any__Manager_internal_int_ {
    __empty: EmptyObject,
}
impl std_experimental_any__Manager_internal_int_ {
    pub unsafe fn _S_manage(
        mut which_: std_experimental_any__Op,
        mut any_: *const std_experimental_any,
        mut arg_: *mut std_experimental_any__Arg,
    ) {
        let mut ptr_: *const i32 =
            (&(*any_)._M_storage._M_buffer as *const std_aligned_storage_8__8__type) as *const i32;
        'switch: {
            match { which_ as i32 } {
                __v if __v == (std_experimental_any__Op__Op_access as i32) => {
                    (*arg_)._M_obj = (ptr_).cast_mut() as *mut ::libc::c_void;
                    break 'switch;
                }
                __v if __v == (std_experimental_any__Op__Op_get_type_info as i32) => {
                    (*arg_)._M_typeinfo =
                        (type_info_of_3(c"i".as_ptr())).as_ptr() as *const std_type_info;
                    break 'switch;
                }
                __v if __v == (std_experimental_any__Op__Op_clone as i32) => {
                    {
                        let __p: *mut i32 = ((&mut (*(*arg_)._M_any)._M_storage._M_buffer
                            as *mut std_aligned_storage_8__8__type)
                            as *mut ::libc::c_void)
                            .cast();
                        (__p).write(*ptr_);
                        __p
                    };
                    ((*(*arg_)._M_any)._M_manager) = (*any_)._M_manager;
                    break 'switch;
                }
                __v if __v == (std_experimental_any__Op__Op_destroy as i32) => {
                    break 'switch;
                }
                __v if __v == (std_experimental_any__Op__Op_xfer as i32) => {
                    {
                        let __p: *mut i32 = ((&mut (*(*arg_)._M_any)._M_storage._M_buffer
                            as *mut std_aligned_storage_8__8__type)
                            as *mut ::libc::c_void)
                            .cast();
                        (__p).write(*(ptr_).cast_mut());
                        __p
                    };
                    ((*(*arg_)._M_any)._M_manager) = (*any_)._M_manager;
                    ((*(any_).cast_mut())._M_manager) = None;
                    break 'switch;
                }
                _ => {}
            }
        };
    }
    pub unsafe fn _S_create_2_int(
        storage_: LvalueRef<std_experimental_any__Storage>,
        value_: RvalueRef<i32>,
    ) {
        let storage_ = storage_.as_ptr() as *mut std_experimental_any__Storage;
        let value_ = value_.as_ptr() as *mut i32;
        let mut addr_: *mut ::libc::c_void = (&mut (*storage_)._M_buffer
            as *mut std_aligned_storage_8__8__type)
            as *mut ::libc::c_void;
        {
            let __p: *mut i32 = (addr_).cast();
            (__p).write(*value_);
            __p
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_experimental_any__Manager_external_int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std_experimental_any__Arg {
    pub _M_obj: *mut ::libc::c_void,
    pub _M_typeinfo: *const std_type_info,
    pub _M_any: *mut std_experimental_any,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_experimental_any {
    _M_manager: Option<
        unsafe fn(
            std_experimental_any__Op,
            *const std_experimental_any,
            *mut std_experimental_any__Arg,
        ),
    >,
    _M_storage: std_experimental_any__Storage,
}
impl std_experimental_any {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, other_: LvalueRef<Const<std_experimental_any>>) {
        let other_ = other_.as_ptr() as *const std_experimental_any;
        (&raw mut (*this)._M_manager).write(None);
        (&raw mut (*this)._M_storage).write(<std_experimental_any__Storage>::default());
        if std_experimental_any::empty(LvalueRef::bind(&raw const (*other_))) {
            ((*this)._M_manager) = None;
        } else {
            let mut arg_: std_experimental_any__Arg = <std_experimental_any__Arg>::default();
            arg_._M_any = this;
            {
                let _arg1: *const std_experimental_any = other_;
                ((*other_)._M_manager).unwrap()(
                    std_experimental_any__Op__Op_clone,
                    _arg1,
                    &mut arg_ as *mut std_experimental_any__Arg,
                )
            };
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, other_: RvalueRef<std_experimental_any>) {
        let other_ = other_.as_ptr() as *mut std_experimental_any;
        (&raw mut (*this)._M_manager).write(None);
        (&raw mut (*this)._M_storage).write(<std_experimental_any__Storage>::default());
        if std_experimental_any::empty(LvalueRef::bind(&raw const (*other_))) {
            ((*this)._M_manager) = None;
        } else {
            let mut arg_: std_experimental_any__Arg = <std_experimental_any__Arg>::default();
            arg_._M_any = this;
            {
                let _arg1: *const std_experimental_any = (other_).cast_const();
                ((*other_)._M_manager).unwrap()(
                    std_experimental_any__Op__Op_xfer,
                    _arg1,
                    &mut arg_ as *mut std_experimental_any__Arg,
                )
            };
        }
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_experimental_any;
        if !(std_experimental_any::empty(LvalueRef::bind((this).cast_const()))) {
            {
                let _arg1: *const std_experimental_any = (this).cast_const();
                ((*this)._M_manager).unwrap()(
                    std_experimental_any__Op__Op_destroy,
                    _arg1,
                    std::ptr::null_mut(),
                )
            };
            ((*this)._M_manager) = None;
        }
    }
    pub unsafe fn swap(this: LvalueRef<Self>, rhs_: LvalueRef<std_experimental_any>) {
        let this = this.as_ptr() as *mut std_experimental_any;
        let rhs_ = rhs_.as_ptr() as *mut std_experimental_any;
        if (std_experimental_any::empty(LvalueRef::bind((this).cast_const())))
            && (std_experimental_any::empty(LvalueRef::bind(&raw const (*rhs_))))
        {
            return;
        }
        if (!(std_experimental_any::empty(LvalueRef::bind((this).cast_const()))))
            && (!(std_experimental_any::empty(LvalueRef::bind(&raw const (*rhs_)))))
        {
            if (this) == (rhs_) {
                return;
            }
            let mut tmp_: std_experimental_any = <std_experimental_any>::default();
            let _dtor_tmp_ = DestroyGuard::new(&raw mut tmp_);
            let mut arg_: std_experimental_any__Arg = <std_experimental_any__Arg>::default();
            arg_._M_any = &mut tmp_ as *mut std_experimental_any;
            {
                let _arg1: *const std_experimental_any = (rhs_).cast_const();
                ((*rhs_)._M_manager).unwrap()(
                    std_experimental_any__Op__Op_xfer,
                    _arg1,
                    &mut arg_ as *mut std_experimental_any__Arg,
                )
            };
            arg_._M_any = rhs_;
            {
                let _arg1: *const std_experimental_any = (this).cast_const();
                ((*this)._M_manager).unwrap()(
                    std_experimental_any__Op__Op_xfer,
                    _arg1,
                    &mut arg_ as *mut std_experimental_any__Arg,
                )
            };
            arg_._M_any = this;
            {
                let _arg1: *const std_experimental_any =
                    (&raw mut tmp_ as *mut std_experimental_any).cast_const();
                (tmp_._M_manager).unwrap()(
                    std_experimental_any__Op__Op_xfer,
                    _arg1,
                    &mut arg_ as *mut std_experimental_any__Arg,
                )
            };
        } else {
            let mut empty_: *mut std_experimental_any =
                if std_experimental_any::empty(LvalueRef::bind((this).cast_const())) {
                    this
                } else {
                    rhs_
                };
            let mut full_: *mut std_experimental_any =
                if std_experimental_any::empty(LvalueRef::bind((this).cast_const())) {
                    rhs_
                } else {
                    this
                };
            let mut arg_: std_experimental_any__Arg = <std_experimental_any__Arg>::default();
            arg_._M_any = empty_;
            {
                let _arg1: *const std_experimental_any = (full_).cast_const();
                ((*full_)._M_manager).unwrap()(
                    std_experimental_any__Op__Op_xfer,
                    _arg1,
                    &mut arg_ as *mut std_experimental_any__Arg,
                )
            };
        }
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_experimental_any;
        return ((*this)._M_manager).is_none();
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.as_ptr() as *const std_experimental_any;
        if std_experimental_any::empty(LvalueRef::bind(this)) {
            return LvalueRef::bind(
                (type_info_of_3(c"v".as_ptr())).as_ptr() as *const std_type_info
            );
        }
        let mut arg_: std_experimental_any__Arg = <std_experimental_any__Arg>::default();
        {
            let _arg1: *const std_experimental_any = this;
            ((*this)._M_manager).unwrap()(
                std_experimental_any__Op__Op_get_type_info,
                _arg1,
                &mut arg_ as *mut std_experimental_any__Arg,
            )
        };
        return LvalueRef::bind(&(*arg_._M_typeinfo));
    }
    pub unsafe fn __is_valid_cast_14_int() -> bool {
        return true;
    }
}
impl Destructible for std_experimental_any {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_experimental_any;
        std_experimental_any::clear(LvalueRef::bind(this));
    }
}
impl CopyAssignable for std_experimental_any {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        rhs_: LvalueRef<Const<std_experimental_any>>,
    ) -> LvalueRef<std_experimental_any> {
        let this = this.as_ptr() as *mut std_experimental_any;
        let rhs_ = rhs_.as_ptr() as *const std_experimental_any;
        {
            temporary!(__tmp_0: std_experimental_any = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_0,
                    std_experimental_any::constructor_2(&raw mut __tmp_0, LvalueRef::bind(rhs_))
                );
                assign!((*this) = RvalueRef(__tmp_0))
            }
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_experimental_any {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        rhs_: RvalueRef<std_experimental_any>,
    ) -> LvalueRef<std_experimental_any> {
        let this = this.as_ptr() as *mut std_experimental_any;
        let rhs_ = rhs_.as_ptr() as *mut std_experimental_any;
        if std_experimental_any::empty(LvalueRef::bind(&raw const (*rhs_))) {
            std_experimental_any::clear(LvalueRef::bind(this));
        } else if (this) != (rhs_) {
            std_experimental_any::clear(LvalueRef::bind(this));
            let mut arg_: std_experimental_any__Arg = <std_experimental_any__Arg>::default();
            arg_._M_any = this;
            {
                let _arg1: *const std_experimental_any = (rhs_).cast_const();
                ((*rhs_)._M_manager).unwrap()(
                    std_experimental_any__Op__Op_xfer,
                    _arg1,
                    &mut arg_ as *mut std_experimental_any__Arg,
                )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_experimental_any {
    fn default() -> Self {
        unsafe {
            std_experimental_any {
                _M_manager: None,
                _M_storage: <std_experimental_any__Storage>::default(),
            }
        }
    }
}
pub unsafe fn any_cast_4(any_: LvalueRef<std_experimental_any>) -> i32 {
    let any_ = any_.as_ptr() as *mut std_experimental_any;
    const _: () = assert!(true, "any::__is_valid_cast<_ValueType>()");;
    let mut p_: *mut i32 = any_cast_5(any_);
    if !(p_).is_null() {
        return *p_;
    }
    __throw_bad_any_cast_0();
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn any_cast_5(mut any_: *mut std_experimental_any) -> *mut i32 {
    if !(any_).is_null() {
        return __any_caster_2((any_).cast_const()) as *mut i32;
    }
    return std::ptr::null_mut();
}
pub static mut in_place_index_6: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
pub static mut allocator_arg_7: std::cell::LazyCell<std_allocator_arg_t> =
    std::cell::LazyCell::new(|| unsafe { <std_allocator_arg_t>::default() });
impl std___cpp2rust_tuple_elements_0__std_experimental_any__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut tag: std_allocator_arg_t,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std___cpp2rust_tuple_elements_1__int_::constructor_3_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(allocator),
        );
        std___cpp2rust_tuple_element_std_experimental_any_::make_1_class_std_allocator_int_(
            &raw mut (*this).element,
            LvalueRef::bind(allocator),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_0__std_experimental_any__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: std_experimental_any,
}
impl std___cpp2rust_tuple_elements_0__std_experimental_any__int_ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_experimental_any__int_>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const std___cpp2rust_tuple_elements_0__std_experimental_any__int_;
        (&raw mut (*this).__base).write((*_a0).__base);
        std_experimental_any::constructor_2(
            &raw mut (*this).element,
            LvalueRef::bind(&(*_a0).element),
        );
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_experimental_any__int_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_experimental_any__int_;
        (&raw mut (*this).__base).write((*_a0).__base);
        std_experimental_any::constructor_3(
            &raw mut (*this).element,
            RvalueRef::bind(&mut (*_a0).element),
        );
    }
}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(
            std___cpp2rust_tuple_element_int_::make_1_class_std_allocator_int_(LvalueRef::bind(
                allocator,
            )),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_2_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_tuple_element_int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_element_int_ {
    pub unsafe fn make_1_class_std_allocator_int_(
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) -> i32 {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        {
            return 0_i32;
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_tuple_element_std_experimental_any_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_element_std_experimental_any_ {
    pub unsafe fn make_1_class_std_allocator_int_(
        __return: *mut std_experimental_any,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        {
            __return.write(<std_experimental_any>::default());
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub unsafe fn __cpp2rust_element_8(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_experimental_any__int_>,
) -> LvalueRef<std_experimental_any> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_experimental_any__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_9(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_std_experimental_any__int_ {
    pub unsafe fn constructor_10_1(
        this: *mut Self,
        mut tag: std_allocator_arg_t,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std___cpp2rust_tuple_elements_0__std_experimental_any__int_::constructor_3_1(
            &raw mut (*this).__elements,
            tag,
            LvalueRef::bind(allocator),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std_experimental_any__int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_tuple_std_experimental_any__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__std_experimental_any__int_,
}
impl std_tuple_std_experimental_any__int_ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std_tuple_std_experimental_any__int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_tuple_std_experimental_any__int_;
        std___cpp2rust_tuple_elements_0__std_experimental_any__int_::constructor_6(
            &raw mut (*this).__elements,
            LvalueRef::bind(&(*_a0).__elements),
        );
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_std_experimental_any__int_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_tuple_std_experimental_any__int_;
        std___cpp2rust_tuple_elements_0__std_experimental_any__int_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
pub unsafe fn get_10(
    t: LvalueRef<std_tuple_std_experimental_any__int_>,
) -> LvalueRef<std_experimental_any> {
    let t = t.as_ptr() as *mut std_tuple_std_experimental_any__int_;
    return LvalueRef::bind(
        (__cpp2rust_element_8(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std_experimental_any,
    );
}
pub unsafe fn get_11(t: LvalueRef<std_tuple_std_experimental_any__int_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_std_experimental_any__int_;
    return LvalueRef::bind(
        (__cpp2rust_element_9(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut i32,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W {
    pub a: std_experimental_any,
}
impl W {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W>>) {
        let _a0 = _a0.as_ptr() as *const W;
        std_experimental_any::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_ptr() as *mut W;
        std_experimental_any::constructor_3(&raw mut (*this).a, RvalueRef::bind(&mut (*_a0).a));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W {
    fn default() -> Self {
        unsafe {
            W {
                a: <std_experimental_any>::default(),
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: std_experimental_any = <std_experimental_any>::default();
    let _dtor_a = DestroyGuard::new(&raw mut a);
    object!(b, std_experimental_any, |b| {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        std_experimental_any::constructor_4_1(b, RvalueRef::bind(temporary!(__tmp_1 = 4)))
    });
    {
        match (match ({
            let mut __tmp_4 = { std_experimental_any::empty(LvalueRef::bind(&raw const a)) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_4);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_3,) => {
                (*__tmp_3).put(std_experimental_any::empty(LvalueRef::bind(&raw const b)));
                &raw mut (*__tmp_3)
            }
        } as *mut Stream,)
        {
            (__tmp_2,) => {
                (*__tmp_2).put(any_cast_4(LvalueRef::bind(&mut b)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(t, std_tuple_std_experimental_any__int_, |t| {
        temporary!(__tmp_5: CxxAllocator<i32> = ZeroInitialization::zero_init());
        std_tuple_std_experimental_any__int_::constructor_10_1(
            t,
            *std::cell::LazyCell::force_mut(&mut *&raw mut allocator_arg_7),
            LvalueRef::bind(temporary!(__tmp_5 = CxxAllocator::zero_init())),
        )
    });
    {
        match ({
            let mut __tmp_7 = {
                std_experimental_any::empty(LvalueRef::bind(
                    &raw const (*((get_10(LvalueRef::bind(&mut t))).as_ptr()
                        as *mut std_experimental_any)),
                ))
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_7);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_6,) => {
                (*__tmp_6).put(*((get_11(LvalueRef::bind(&mut t))).as_ptr() as *mut i32));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn type_info_of_3(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_12 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_13);
        'loop_: while !((node).is_null()) {
            'for_body: {
                if (libc::strcmp(
                    std_type_info::name(LvalueRef::bind(&raw const (*node).info)),
                    name,
                )) == (0)
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_13)) = {
        let __p: *mut Node_12 = Box::leak(Box::new(<Node_12>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_13));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_13))).info);
}
pub unsafe fn integral_constant_convert_14(_a0: LvalueRef<Const<TrueType>>) -> bool {
    let _a0 = _a0.as_ptr() as *const TrueType;
    return true;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_12 {
    pub info: std_type_info,
    pub next: *mut Node_12,
}
static mut first_13: std::cell::LazyCell<*mut Node_12> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_1 {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std_aligned_storage_8__8__type {
    pub __data: [u8; 8],
    pub __align: anon_1,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___and__std_is_same_int__int___std_is_copy_constructible_int__ {
    __empty: EmptyObject,
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
impl CopyAssignable for std_tuple_std_experimental_any__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_experimental_any__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std_experimental_any__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_experimental_any__int_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_6);
    std::cell::LazyCell::force(&*&raw const allocator_arg_7);
}
