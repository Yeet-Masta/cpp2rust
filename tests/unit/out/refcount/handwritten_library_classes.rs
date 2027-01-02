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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct __jmp_buf_tag {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(2)]
    pub __target: Box<[u64]>,
    #[offset(16)]
    pub __mask_was_saved: i32,
    #[offset(24)]
    pub __saved_mask: u64,
}
pub fn __cpp2rust_save_mask_0(mut env: Ptr<__jmp_buf_tag>, mut save: i32) -> Ptr<u64> {
    field!(env, __mask_was_saved).write(save);
    if save != 0 {
        let error: Value<i32> = Rc::new(RefCell::new(0));
        let __rhs = {
            let (__mask, __error) = libcc2rs::signal_mask(-1_i32, 0_u64);
            (error.as_pointer()).write(__error);
            __mask
        };
        field!(env, __saved_mask).write(__rhs);
    }
    return array_field_ptr!(env, __target);
}
pub fn longjmp_1(mut env: Ptr<__jmp_buf_tag>, mut value: i32) {
    if field!(env, __mask_was_saved).read() != 0 {
        let error: Value<i32> = Rc::new(RefCell::new(0));
        {
            let (__mask, __error) = libcc2rs::signal_mask(2, field!(env, __saved_mask).read());
            (error.as_pointer()).write(__error);
            __mask
        };
    }
    libcc2rs::long_jump(
        array_elem!(env, __target, 0).read(),
        array_elem!(env, __target, 1).read(),
        value,
    );
}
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_alloc {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_alloc::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_alloc {
    fn delete_virtual(__p: Ptr<std_bad_alloc>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_alloc");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_alloc>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_alloc>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_integer_sequence_unsigned_long__0__1__2_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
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
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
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
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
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
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, __what).decay();
    }
}
impl Destructible for std_logic_error {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_runtime_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_runtime_error {
    fn delete_virtual(__p: Ptr<std_runtime_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, __what).decay();
    }
}
impl Destructible for std_runtime_error {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct my_vec_Tr_ {
    #[offset(0)]
    #[byte_size(8)]
    b: Ptr<Tr>,
    #[offset(8)]
    #[byte_size(8)]
    e: Ptr<Tr>,
    #[offset(16)]
    #[byte_size(8)]
    c: Ptr<Tr>,
}
impl my_vec_Tr_ {
    fn raw_(mut n: usize) -> Ptr<Tr> {
        return ({ throwing_operator_New_3((n as u64).wrapping_mul(4usize as u64) as usize) })
            .reinterpret_cast::<Tr>();
    }
    fn grow(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut n: usize = { my_vec_Tr_::size(LvalueRef::bind(this.clone())) };
        let mut k: usize = if n != 0 {
            (2_usize).wrapping_mul(n)
        } else {
            2_usize
        };
        let mut p: Ptr<Tr> = { my_vec_Tr_::raw_(k) };
        let mut q: Ptr<Tr> = (p).clone();
        match ::libcc2rs::catch::<()>(&["..."], || {
            {
                let mut i: Ptr<Tr> = field!(this, b).cloned();
                'loop_: while { (i).clone() } != { field!(this, e).cloned() } {
                    'for_body: {
                        {
                            let __p = ((q).to_any()).reinterpret_cast::<Tr>();
                            Tr::constructor_2(__p.clone(), LvalueRef::bind((i).clone()));
                            __p
                        };
                    }
                    {
                        i.prefix_inc();
                        q.prefix_inc()
                    };
                }
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                'loop_: while { (q).clone() } != { (p).clone() } {
                    {
                        <Tr as Destructible>::destroy(LvalueRef::bind((*q.prefix_dec()).clone()))
                    };
                }
                libcc2rs::c_free((p).to_any());
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        {
            my_vec_Tr_::clear(LvalueRef::bind(this.clone()))
        };
        libcc2rs::c_free((field!(this, b).cloned()).to_any());
        field!(this, b).write((p).clone());
        field!(this, e).write((q).clone());
        field!(this, c).write(p.offset((k) as isize));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<my_vec_Tr_>>) {
        let o = o.const_cast();
        field!(this, b).write(Ptr::<Tr>::null());
        field!(this, e).write(Ptr::<Tr>::null());
        field!(this, c).write(Ptr::<Tr>::null());
        let __rhs = {
            let __rhs = { my_vec_Tr_::raw_({ my_vec_Tr_::size(LvalueRef::bind((o).clone())) }) };
            field!(this, e).write(__rhs);
            field!(this, e).cloned()
        };
        field!(this, b).write(__rhs);
        let __rhs = field!(this, b)
            .cloned()
            .offset(({ my_vec_Tr_::size(LvalueRef::bind((o).clone())) }) as isize);
        field!(this, c).write(__rhs);
        {
            let __begin0: Value<Ptr<Tr>> = Rc::new(RefCell::new({
                my_vec_Tr_::begin_17(LvalueRef::bind((o).clone()))
            }));
            let __end0: Value<Ptr<Tr>> = Rc::new(RefCell::new({
                my_vec_Tr_::end_18(LvalueRef::bind((o).clone()))
            }));
            'loop_: for _ in Iterator::new(
                (__begin0.as_pointer()).bind_lvalue(),
                (__end0.as_pointer()).bind_lvalue_const(),
            ) {
                let x: Ptr<Tr> = (*__begin0.borrow()).clone();
                {
                    let __p = ((field!(this, e).with_mut(|__v| __v.postfix_inc())).to_any())
                        .reinterpret_cast::<Tr>();
                    Tr::constructor_2(__p.clone(), LvalueRef::bind((x).clone()));
                    __p
                };
            }
        }
    }
    pub fn constructor_4(this: Ptr<Self>, o: RvalueRef<my_vec_Tr_>) {
        let o = o.as_pointer();
        field!(this, b).write({ temporary!(__tmp_0: Value<AnyPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_0 = Rc::new(RefCell::new(Ptr::<()>::null().to_any() ))); exchange_4 ( LvalueRef ::bind ( field_ptr!(o , b) ) , RvalueRef ::bind ( __tmp_0.as_pointer() ) , ) }   } );
        field!(this, e).write({ temporary!(__tmp_1: Value<AnyPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_1 = Rc::new(RefCell::new(Ptr::<()>::null().to_any() ))); exchange_4 ( LvalueRef ::bind ( field_ptr!(o , e) ) , RvalueRef ::bind ( __tmp_1.as_pointer() ) , ) }   } );
        field!(this, c).write({ temporary!(__tmp_2: Value<AnyPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_2 = Rc::new(RefCell::new(Ptr::<()>::null().to_any() ))); exchange_4 ( LvalueRef ::bind ( field_ptr!(o , c) ) , RvalueRef ::bind ( __tmp_2.as_pointer() ) , ) }   } );
    }
    pub fn copy_assign(
        this: LvalueRef<Self>,
        o: ParameterObject<my_vec_Tr_>,
    ) -> LvalueRef<my_vec_Tr_> {
        let o = o.as_pointer();
        let this = this.as_pointer();
        {
            my_vec_Tr_::swap(LvalueRef::bind(this.clone()), LvalueRef::bind((o).clone()))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn swap(this: LvalueRef<Self>, o: LvalueRef<my_vec_Tr_>) {
        let this = this.as_pointer();
        let o = o.as_pointer();
        swap(
            (field_ptr!(this, b)).bind_lvalue(),
            (field_ptr!(o, b)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, e)).bind_lvalue(),
            (field_ptr!(o, e)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, c)).bind_lvalue(),
            (field_ptr!(o, c)).bind_lvalue(),
        );
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while { field!(this, e).cloned() } != { field!(this, b).cloned() } {
            {
                <Tr as Destructible>::destroy(LvalueRef::bind(
                    field!(this, e).with_mut(|__v| __v.prefix_dec().clone()),
                ))
            };
        }
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((field!(this, e).cloned() - field!(this, b).cloned()) as i64) as usize;
    }
    pub fn operator_index(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Tr> {
        let this = this.as_pointer();
        return LvalueRef::bind(field!(this, b).cloned().offset((i) as isize));
    }
    pub fn begin_15(this: LvalueRef<Self>) -> Ptr<Tr> {
        let this = this.as_pointer();
        return field!(this, b).cloned();
    }
    pub fn begin_17(this: LvalueRef<Const<Self>>) -> Ptr<Tr> {
        let this = this.const_cast();
        return field!(this, b).cloned();
    }
    pub fn end_18(this: LvalueRef<Const<Self>>) -> Ptr<Tr> {
        let this = this.const_cast();
        return field!(this, e).cloned();
    }
    pub fn erase(this: LvalueRef<Self>, mut i: Ptr<Tr>) -> Ptr<Tr> {
        let this = this.as_pointer();
        {
            let mut j: Ptr<Tr> = i.offset((1) as isize);
            'loop_: while { (j).clone() } != { field!(this, e).cloned() } {
                'for_body: {
                    assign!(*j.offset((-1_i32) as isize) = *j);
                }
                j.prefix_inc();
            }
        }
        ({
            <Tr as Destructible>::destroy(LvalueRef::bind(
                field!(this, e).with_mut(|__v| __v.prefix_dec().clone()),
            ))
        });
        return i;
    }
    pub fn emplace_back_11_int_ref(this: LvalueRef<Self>, a: LvalueRef<i32>) -> LvalueRef<Tr> {
        let this = this.as_pointer();
        let a = a.as_pointer();
        if { field!(this, e).cloned() } == { field!(this, c).cloned() } {
            {
                my_vec_Tr_::grow(LvalueRef::bind(this.clone()))
            };
        }
        return LvalueRef::bind({
            let __p = ((field!(this, e).with_mut(|__v| __v.postfix_inc())).to_any())
                .reinterpret_cast::<Tr>();
            Tr::constructor_1(__p.clone(), a.read());
            __p
        });
    }
}
impl Destructible for my_vec_Tr_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            my_vec_Tr_::clear(LvalueRef::bind(this.clone()))
        };
        libcc2rs::c_free((field!(this, b).cloned()).to_any());
    }
}
impl CopyAssignable for my_vec_Tr_ {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            my_vec_Tr_::constructor_3(LvalueRef::bind(src.const_cast()))
        );
        my_vec_Tr_::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
impl MoveAssignable for my_vec_Tr_ {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            my_vec_Tr_::constructor_4(RvalueRef::bind(src.as_pointer()))
        );
        my_vec_Tr_::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
impl Default for my_vec_Tr_ {
    fn default() -> Self {
        {
            my_vec_Tr_ {
                b: Ptr::<Tr>::null(),
                e: Ptr::<Tr>::null(),
                c: Ptr::<Tr>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct my_vec_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(8)]
    b: Ptr<Vec<i8>>,
    #[offset(8)]
    #[byte_size(8)]
    e: Ptr<Vec<i8>>,
    #[offset(16)]
    #[byte_size(8)]
    c: Ptr<Vec<i8>>,
}
impl my_vec_std_basic_string_char__ {
    fn raw_(mut n: usize) -> Ptr<Vec<i8>> {
        return ({ throwing_operator_New_3((n as u64).wrapping_mul(32usize as u64) as usize) })
            .reinterpret_cast::<Vec<i8>>();
    }
    fn grow(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut n: usize = { my_vec_std_basic_string_char__::size(LvalueRef::bind(this.clone())) };
        let mut k: usize = if n != 0 {
            (2_usize).wrapping_mul(n)
        } else {
            2_usize
        };
        let mut p: Ptr<Vec<i8>> = { my_vec_std_basic_string_char__::raw_(k) };
        let mut q: Ptr<Vec<i8>> = (p).clone();
        match ::libcc2rs::catch::<()>(&["..."], || {
            {
                let mut i: Ptr<Vec<i8>> = field!(this, b).cloned();
                'loop_: while { (i).clone() } != { field!(this, e).cloned() } {
                    'for_body: {
                        {
                            let __p = ((q).to_any()).reinterpret_cast::<Vec<i8>>();
                            (__p.clone()).write(i.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
                            __p
                        };
                    }
                    {
                        i.prefix_inc();
                        q.prefix_inc()
                    };
                }
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                'loop_: while { (q).clone() } != { (p).clone() } {
                    Destructible::destroy(ReferenceBinding::bind_lvalue((*q.prefix_dec()).clone()));
                }
                libcc2rs::c_free((p).to_any());
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        {
            my_vec_std_basic_string_char__::clear(LvalueRef::bind(this.clone()))
        };
        libcc2rs::c_free((field!(this, b).cloned()).to_any());
        field!(this, b).write((p).clone());
        field!(this, e).write((q).clone());
        field!(this, c).write(p.offset((k) as isize));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, l: ParameterObject<CxxInitializerList<Vec<i8>>>) {
        let l = l.as_pointer();
        field!(this, b).write(Ptr::<Vec<i8>>::null());
        field!(this, e).write(Ptr::<Vec<i8>>::null());
        field!(this, c).write(Ptr::<Vec<i8>>::null());
        {
            let __begin0: Value<Ptr<Vec<i8>>> =
                Rc::new(RefCell::new({ (*l.upgrade().deref()).begin() }));
            let __end0: Value<Ptr<Vec<i8>>> =
                Rc::new(RefCell::new({ (*l.upgrade().deref()).end() }));
            'loop_: for _ in Iterator::new(
                (__begin0.as_pointer()).bind_lvalue(),
                (__end0.as_pointer()).bind_lvalue_const(),
            ) {
                let x: Ptr<Vec<i8>> = (*__begin0.borrow()).clone();
                {
                    my_vec_std_basic_string_char__::push_back(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((x).clone()),
                    )
                };
            }
        }
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while { field!(this, e).cloned() } != { field!(this, b).cloned() } {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                field!(this, e).with_mut(|__v| __v.prefix_dec().clone()),
            ));
        }
    }
    pub fn push_back(this: LvalueRef<Self>, x: LvalueRef<Const<Vec<i8>>>) {
        let this = this.as_pointer();
        let x = x.const_cast();
        if { field!(this, e).cloned() } == { field!(this, c).cloned() } {
            let t: Value<Vec<i8>> = Rc::new(RefCell::new((*x.upgrade().deref()).clone()));
            let _dtor_t = DestroyGuard::new(&t);
            {
                my_vec_std_basic_string_char__::emplace_back_11_class_std_basic_string_char_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(t.as_pointer()),
                )
            };
        } else {
            {
                my_vec_std_basic_string_char__::emplace_back_11_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (x ).clone() ) , )
            };
        }
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((field!(this, e).cloned() - field!(this, b).cloned()) as i64) as usize;
    }
    pub fn operator_index(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(field!(this, b).cloned().offset((i) as isize));
    }
    pub fn begin_15(this: LvalueRef<Self>) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        return field!(this, b).cloned();
    }
    pub fn end_16(this: LvalueRef<Self>) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        return field!(this, e).cloned();
    }
    pub fn emplace_back_11_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        a: RvalueRef<Vec<i8>>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let a = a.as_pointer();
        if { field!(this, e).cloned() } == { field!(this, c).cloned() } {
            {
                my_vec_std_basic_string_char__::grow(LvalueRef::bind(this.clone()))
            };
        }
        return LvalueRef::bind({
            let __p = ((field!(this, e).with_mut(|__v| __v.postfix_inc())).to_any())
                .reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(a.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            __p
        });
    }
    pub fn emplace_back_11_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        a: LvalueRef<Const<Vec<i8>>>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let a = a.const_cast();
        if { field!(this, e).cloned() } == { field!(this, c).cloned() } {
            {
                my_vec_std_basic_string_char__::grow(LvalueRef::bind(this.clone()))
            };
        }
        return LvalueRef::bind({
            let __p = ((field!(this, e).with_mut(|__v| __v.postfix_inc())).to_any())
                .reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({ (*a.upgrade().deref()).clone() });
            __p
        });
    }
}
impl Destructible for my_vec_std_basic_string_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            my_vec_std_basic_string_char__::clear(LvalueRef::bind(this.clone()))
        };
        libcc2rs::c_free((field!(this, b).cloned()).to_any());
    }
}
impl Default for my_vec_std_basic_string_char__ {
    fn default() -> Self {
        {
            my_vec_std_basic_string_char__ {
                b: Ptr::<Vec<i8>>::null(),
                e: Ptr::<Vec<i8>>::null(),
                c: Ptr::<Vec<i8>>::null(),
            }
        }
    }
}
impl my_fn_int__int__ {
    pub fn constructor_2_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, buf).write((0..24).map(|_| 0_u8).collect::<Box<[u8]>>());
        field!(this, vt).write({
            my_fn_int__int__::table_2_class__lambda_at_handwritten_library_classes_cpp_295_24_()
        });
        {
            {
                let __p = ((array_field_ptr!(this, buf)).to_any())
                    .reinterpret_cast::<FnPtr<fn(i32) -> i32>>();
                (__p.clone()).write((*f.upgrade().deref()).move_from());
                __p
            };
        }
    }
}
impl my_fn_int__int__ {
    pub fn constructor_2_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, buf).write((0..24).map(|_| 0_u8).collect::<Box<[u8]>>());
        field!(this, vt).write({
            my_fn_int__int__::table_2_class__lambda_at_handwritten_library_classes_cpp_297_7_()
        });
        {
            {
                let __p = ((array_field_ptr!(this, buf)).to_any())
                    .reinterpret_cast::<Ptr<FnPtr<fn(i32) -> i32>>>();
                (__p.clone()).write(Ptr::alloc((*f.upgrade().deref()).move_from()));
                __p
            };
        }
    }
}
thread_local!(
    static N_5: Value<usize> = Rc::new(RefCell::new((3_usize).wrapping_mul(8usize as usize)));
);
thread_local!(
    static small_6: Value<bool> = Rc::new(RefCell::new(8usize <= N_5.with(|rc| *rc.borrow())));
);
thread_local!(
    static small_7: Value<bool> = Rc::new(RefCell::new(72usize <= N_5.with(|rc| *rc.borrow())));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct my_fn_int__int___VT {
    #[offset(0)]
    #[byte_size(8)]
    pub call: FnPtr<fn(AnyPtr, RvalueRef<i32>) -> i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub copy: FnPtr<fn(AnyPtr, AnyPtr)>,
    #[offset(16)]
    #[byte_size(8)]
    pub destroy: FnPtr<fn(AnyPtr)>,
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(32)]
pub struct my_fn_int__int__ {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(24)]
    buf: Box<[u8]>,
    #[offset(24)]
    #[byte_size(8)]
    vt: Ptr<my_fn_int__int___VT>,
}
impl my_fn_int__int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<my_fn_int__int__>>) {
        let o = o.const_cast();
        field!(this, buf).write((0..24).map(|_| 0_u8).collect::<Box<[u8]>>());
        field!(this, vt).write(field!(o, vt).cloned());
        if !(field!(this, vt).cloned()).is_null() {
            {
                field!(field!(this, vt).cloned(), copy).cloned().call(
                    (array_field_ptr!(this, buf)).to_any(),
                    (array_field_ptr!(o, buf)).to_any(),
                )
            };
        }
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>, a: i32) -> i32 {
        let this = this.const_cast();
        let a: Value<i32> = Rc::new(RefCell::new(a));
        if !(!(field!(this, vt).cloned()).is_null()) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_logic_error as ZeroInitialization>::zero_init());
                    std_logic_error::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"empty"),
                    );
                    __p
                },
                "std::logic_error",
                [
                    ("St11logic_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
        return {
            field!(field!(this, vt).cloned(), call).cloned().call(
                (array_field_ptr!(this, buf)).to_any(),
                RvalueRef::bind(a.as_pointer()),
            )
        };
    }
    fn get_1_class__lambda_at_handwritten_library_classes_cpp_295_24_(
        mut p: AnyPtr,
    ) -> Ptr<FnPtr<fn(i32) -> i32>> {
        {
            return p.reinterpret_cast::<FnPtr<fn(i32) -> i32>>();
        }
        panic!("ub: non-void function does not return a value")
    }
    fn get_1_class__lambda_at_handwritten_library_classes_cpp_297_7_(
        mut p: AnyPtr,
    ) -> Ptr<FnPtr<fn(i32) -> i32>> {
        {
            return p.reinterpret_cast::<Ptr<FnPtr<fn(i32) -> i32>>>().read();
        }
        panic!("ub: non-void function does not return a value")
    }
    fn table_2_class__lambda_at_handwritten_library_classes_cpp_295_24_() -> Ptr<my_fn_int__int___VT>
    {
        return t_8.with(|v| v.as_pointer());
    }
    fn table_2_class__lambda_at_handwritten_library_classes_cpp_297_7_() -> Ptr<my_fn_int__int___VT>
    {
        return t_9.with(|v| v.as_pointer());
    }
}
impl CopyAssignable for my_fn_int__int__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<my_fn_int__int__>>,
    ) -> LvalueRef<my_fn_int__int__> {
        let this = this.as_pointer();
        let o = o.const_cast();
        if this != (o) {
            {
                <my_fn_int__int__ as Destructible>::destroy(LvalueRef::bind(this.clone()))
            };
            {
                let __p = ((this).to_any()).reinterpret_cast::<my_fn_int__int__>();
                my_fn_int__int__::constructor_3(__p.clone(), LvalueRef::bind((o).clone()));
                __p
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for my_fn_int__int__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !(field!(this, vt).cloned()).is_null() {
            {
                field!(field!(this, vt).cloned(), destroy)
                    .cloned()
                    .call((array_field_ptr!(this, buf)).to_any())
            };
        }
    }
}
impl Default for my_fn_int__int__ {
    fn default() -> Self {
        {
            my_fn_int__int__ {
                buf: (0..24).map(|_| 0_u8).collect::<Box<[u8]>>(),
                vt: Ptr::<my_fn_int__int___VT>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct my_CB {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<my_CB_VTable>,
    #[offset(8)]
    pub n: i64,
}
pub struct my_CB_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<my_CB>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<my_CB>),
    pub __destroy: fn(Ptr<my_CB>),
    pub kill: fn(LvalueRef<my_CB>),
}
impl my_CB {
    const __VTABLE_0: my_CB_VTable = my_CB_VTable {
        __type: TypeInfo::of::<my_CB>(c"N2my2CBE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        kill: |__this| pure_virtual_call(),
    };
    pub fn kill_virtual(this: LvalueRef<my_CB>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().kill;
        __f(this)
    }
}
impl my_CB {
    fn delete_virtual(__p: Ptr<my_CB>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl my_CB {
    fn destroy_virtual(this: LvalueRef<my_CB>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl my_CB {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&my_CB::__VTABLE_0));
        field!(this, n).write(1_i64);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<my_CB>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&my_CB::__VTABLE_0));
        field!(this, n).write(field!(_a0, n).read());
    }
}
impl Destructible for my_CB {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&my_CB::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl my_rc_Sq_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut q: Ptr<Sq>) {
        field!(this, p).write((q).clone());
        field!(this, cb).write(
            ({
                let __p = Ptr::alloc(<my_rc_Sq__P_Sq_ as ZeroInitialization>::zero_init());
                my_rc_Sq__P_Sq_::constructor_1(__p.clone(), (q).clone());
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct my_rc_Sq__P_Sq_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: my_CB,
    #[offset(16)]
    #[byte_size(8)]
    pub p: Ptr<Sq>,
}
impl my_rc_Sq__P_Sq_ {
    const __VTABLE_0: my_CB_VTable = my_CB_VTable {
        __type: TypeInfo::of::<my_rc_Sq__P_Sq_>(c"N2my2rcI2SqE1PIS1_EE"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<my_rc_Sq__P_Sq_>(offset_of_field!(my_rc_Sq__P_Sq_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<my_rc_Sq__P_Sq_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<my_rc_Sq__P_Sq_>(offset_of_field!(my_rc_Sq__P_Sq_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<my_rc_Sq__P_Sq_>(offset_of_field!(my_rc_Sq__P_Sq_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        kill: |__this| {
            my_rc_Sq__P_Sq_::kill(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<my_rc_Sq__P_Sq_>(offset_of_field!(my_rc_Sq__P_Sq_, __base)),
            ))
        },
    };
    pub fn kill_virtual(this: LvalueRef<my_rc_Sq__P_Sq_>) {
        my_CB::kill_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl my_rc_Sq__P_Sq_ {
    fn delete_virtual(__p: Ptr<my_rc_Sq__P_Sq_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl my_rc_Sq__P_Sq_ {
    fn destroy_virtual(this: LvalueRef<my_rc_Sq__P_Sq_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl my_rc_Sq__P_Sq_ {
    pub fn constructor_1(this: Ptr<Self>, mut q: Ptr<Sq>) {
        my_CB::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&my_rc_Sq__P_Sq_::__VTABLE_0));
        field!(this, p).write((q).clone());
    }
    pub fn kill(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, p).cloned();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<my_rc_Sq__P_Sq_>>) {
        let _a0 = _a0.const_cast();
        my_CB::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&my_rc_Sq__P_Sq_::__VTABLE_0));
        field!(this, p).write(field!(_a0, p).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<my_rc_Sq__P_Sq_>) {
        let _a0 = _a0.as_pointer();
        my_CB::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&my_rc_Sq__P_Sq_::__VTABLE_0));
        field!(this, p).write({ (*_a0.upgrade().deref()).p.clone() });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct my_rc_Sq_ {
    #[offset(0)]
    #[byte_size(8)]
    p: Ptr<Sq>,
    #[offset(8)]
    #[byte_size(8)]
    cb: Ptr<my_CB>,
}
impl my_rc_Sq_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn use_(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return if !(field!(this, cb).cloned()).is_null() {
            field!(field!(this, cb).cloned(), n).read()
        } else {
            0_i64
        };
    }
}
impl Destructible for my_rc_Sq_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if (!(field!(this, cb).cloned()).is_null())
            && (!(field!(field!(this, cb).cloned(), n).with_mut(|__v| __v.prefix_dec().clone())
                != 0))
        {
            {
                my_CB::kill_virtual(LvalueRef::bind(field!(this, cb).cloned()))
            };
            {
                let __p = field!(this, cb).cloned();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
        }
    }
}
impl Default for my_rc_Sq_ {
    fn default() -> Self {
        {
            my_rc_Sq_ {
                p: Ptr::<Sq>::null(),
                cb: Ptr::<my_CB>::null(),
            }
        }
    }
}
impl my_rc_Shape_ {
    pub fn constructor_4_1(this: Ptr<Self>, o: LvalueRef<Const<my_rc_Sq_>>) {
        let o = o.const_cast();
        field!(this, p).write((field!(o, p).cloned()).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, cb).write(field!(o, cb).cloned());
        if !(field!(this, cb).cloned()).is_null() {
            field!(field!(this, cb).cloned(), n).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct my_rc_Shape_ {
    #[offset(0)]
    #[byte_size(8)]
    p: Ptr<Shape>,
    #[offset(8)]
    #[byte_size(8)]
    cb: Ptr<my_CB>,
}
impl my_rc_Shape_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<my_rc_Shape_>>) {
        let o = o.const_cast();
        field!(this, p).write(field!(o, p).cloned());
        field!(this, cb).write(field!(o, cb).cloned());
        if !(field!(this, cb).cloned()).is_null() {
            field!(field!(this, cb).cloned(), n).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    pub fn copy_assign(
        this: LvalueRef<Self>,
        o: ParameterObject<my_rc_Shape_>,
    ) -> LvalueRef<my_rc_Shape_> {
        let o = o.as_pointer();
        let this = this.as_pointer();
        swap(
            (field_ptr!(this, p)).bind_lvalue(),
            (field_ptr!(o, p)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, cb)).bind_lvalue(),
            (field_ptr!(o, cb)).bind_lvalue(),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Shape> {
        let this = this.const_cast();
        return field!(this, p).cloned();
    }
}
impl Destructible for my_rc_Shape_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if (!(field!(this, cb).cloned()).is_null())
            && (!(field!(field!(this, cb).cloned(), n).with_mut(|__v| __v.prefix_dec().clone())
                != 0))
        {
            {
                my_CB::kill_virtual(LvalueRef::bind(field!(this, cb).cloned()))
            };
            {
                let __p = field!(this, cb).cloned();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
        }
    }
}
impl CopyAssignable for my_rc_Shape_ {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            my_rc_Shape_::constructor_3(LvalueRef::bind(src.const_cast()))
        );
        my_rc_Shape_::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
impl MoveAssignable for my_rc_Shape_ {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            my_rc_Shape_::constructor_3(LvalueRef::bind(src.as_pointer()))
        );
        my_rc_Shape_::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
impl Default for my_rc_Shape_ {
    fn default() -> Self {
        {
            my_rc_Shape_ {
                p: Ptr::<Shape>::null(),
                cb: Ptr::<my_CB>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct my_leaf_0__int_ {
    #[offset(0)]
    pub v: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct my_leaf_1__std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(32)]
    pub v: Vec<i8>,
}
impl my_leaf_1__std_basic_string_char__ {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<my_leaf_1__std_basic_string_char__>) {
        let _a0 = _a0.as_pointer();
        field!(this, v).write(field!(_a0, v).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct my_leaf_2__double_ {
    #[offset(0)]
    pub v: f64,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_
{
    #[offset(0)]
    #[byte_size(4)]
    pub __base: my_leaf_0__int_,
    #[offset(8)]
    #[byte_size(32)]
    pub __base_1: my_leaf_1__std_basic_string_char__,
    #[offset(40)]
    #[byte_size(8)]
    pub __base_2: my_leaf_2__double_,
}
impl my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut t_0: i32,
        t_1: ParameterObject<Vec<i8>>,
        mut t_2: f64,
    ) {
        let t_1 = t_1.as_pointer();
        field!(this, __base).write(my_leaf_0__int_ { v: t_0 });
        field!(this, __base_1).write(my_leaf_1__std_basic_string_char__ {
            v: t_1.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(this, __base_2).write(my_leaf_2__double_ { v: t_2 });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        my_leaf_1__std_basic_string_char__::constructor_3(
            field_ptr!(this, __base_1),
            RvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        field!(this, __base_2).write({ (*_a0.upgrade().deref()).__base_2 });
    }
    pub fn apply_2_class__lambda_at_handwritten_library_classes_cpp_319_11_(
        this: LvalueRef<Self>,
        f: RvalueRef<FnPtr<Generic>>,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<i32>, LvalueRef<Vec<i8>>, LvalueRef<f64>)>(0)
                .call(
                    LvalueRef::bind(field_ptr!(field_ptr!(this, __base), v)),
                    LvalueRef::bind(field_ref!(field_ptr!(this, __base_1), v).as_pointer()),
                    LvalueRef::bind(field_ptr!(field_ptr!(this, __base_2), v)),
                )
        };
        return;
    }
}
pub fn get_10(l: LvalueRef<my_leaf_1__std_basic_string_char__>) -> LvalueRef<Vec<i8>> {
    let l = l.as_pointer();
    return LvalueRef::bind(field_ref!(l, v).as_pointer());
}
pub fn get_11(l: LvalueRef<my_leaf_2__double_>) -> LvalueRef<f64> {
    let l = l.as_pointer();
    return LvalueRef::bind(field_ptr!(l, v));
}
thread_local!(
    static t_8: Value<my_fn_int__int___VT> = Rc::new(RefCell::new(my_fn_int__int___VT {
        call: FnPtr::<fn(AnyPtr, RvalueRef<i32>) -> i32>::new(
            |mut p: AnyPtr, a: RvalueRef<i32>| -> i32 {
                {
                    let a = a.as_pointer();
                    return {
                        ({ (    * ( { my_fn_int__int__::get_1_class__lambda_at_handwritten_library_classes_cpp_295_24_ ( p , ) } ) .upgrade().deref()     ).clone() }) .call (  a.read()  , )
                    };
                }
            },
        ),
        copy: FnPtr::<fn(AnyPtr, AnyPtr)>::new(|mut d: AnyPtr, mut s: AnyPtr| {
            {
                let __p = (d).reinterpret_cast::<FnPtr<fn(i32) -> i32>>();
                (__p.clone()).write(( * ( { my_fn_int__int__::get_1_class__lambda_at_handwritten_library_classes_cpp_295_24_ ( (s ).clone() , ) } ) .upgrade().deref() ) .copy_from() ) ;
                __p
            };
        }),
        destroy: FnPtr::<fn(AnyPtr)>::new(|mut p: AnyPtr| {
            _ = {
                my_fn_int__int__::get_1_class__lambda_at_handwritten_library_classes_cpp_295_24_(
                    (p).clone(),
                )
            };
        }),
    }));
);
thread_local!(
    static t_9: Value<my_fn_int__int___VT> = Rc::new(RefCell::new(my_fn_int__int___VT {
        call: FnPtr::<fn(AnyPtr, RvalueRef<i32>) -> i32>::new(
            |mut p: AnyPtr, a: RvalueRef<i32>| -> i32 {
                {
                    let a = a.as_pointer();
                    return {
                        ({ (    * ( { my_fn_int__int__::get_1_class__lambda_at_handwritten_library_classes_cpp_297_7_ ( p , ) } ) .upgrade().deref()     ).clone() }) .call (  a.read()  , )
                    };
                }
            },
        ),
        copy: FnPtr::<fn(AnyPtr, AnyPtr)>::new(|mut d: AnyPtr, mut s: AnyPtr| {
            {
                let __p = (d).reinterpret_cast::<Ptr<FnPtr<fn(i32) -> i32>>>();
                (__p.clone()).write(Ptr::alloc( ( * ( { my_fn_int__int__::get_1_class__lambda_at_handwritten_library_classes_cpp_297_7_ ( (s ).clone() , ) } ) .upgrade().deref() ) .copy_from() ) ) ;
                __p
            };
        }),
        destroy: FnPtr::<fn(AnyPtr)>::new(|mut p: AnyPtr| {
            {
                let __p = {
                    my_fn_int__int__::get_1_class__lambda_at_handwritten_library_classes_cpp_297_7_(
                        (p).clone(),
                    )
                };
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
        }),
    }));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Tr {
    #[offset(0)]
    pub id: i32,
}
impl Tr {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, id).write(i);
        (*live_12.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Tr>>) {
        let o = o.const_cast();
        field!(this, id).write(field!(o, id).read());
        if (throws_13.with(|rc| *rc.borrow()) != 0)
            && (!((*(*throws_13.with(Value::clone).borrow_mut()).prefix_dec()) != 0))
        {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                    std_runtime_error::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"copy"),
                    );
                    __p
                },
                "std::runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
        (*live_12.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for Tr {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*live_12.with(Value::clone).borrow_mut()).prefix_dec();
    }
}
thread_local!(
    pub static live_12: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static throws_13: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Shape {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Shape_VTable>,
}
pub struct Shape_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Shape>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Shape>),
    pub __destroy: fn(Ptr<Shape>),
    pub area: fn(LvalueRef<Const<Shape>>) -> f64,
}
impl Shape {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Shape>(c"5Shape"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        area: |__this| pure_virtual_call(),
    };
    pub fn area_virtual(this: LvalueRef<Const<Shape>>) -> f64 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().area;
        __f(this)
    }
}
impl Shape {
    fn delete_virtual(__p: Ptr<Shape>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Shape {
    fn destroy_virtual(this: LvalueRef<Shape>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Shape {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Shape>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
}
impl Destructible for Shape {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
        printf!(b"~Shape ");
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Sq {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Shape,
    #[offset(8)]
    pub s: f64,
}
impl Sq {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Sq>(c"2Sq"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Sq>(offset_of_field!(Sq, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Sq>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Sq>(offset_of_field!(Sq, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Sq>(offset_of_field!(Sq, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| {
            Sq::area(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Sq>(offset_of_field!(Sq, __base)),
            ))
        },
    };
    pub fn area_virtual(this: LvalueRef<Const<Sq>>) -> f64 {
        Shape::area_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Sq {
    fn delete_virtual(__p: Ptr<Sq>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Sq {
    fn destroy_virtual(this: LvalueRef<Sq>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Sq {
    pub fn constructor_1(this: Ptr<Self>, mut x: f64) {
        Shape::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sq::__VTABLE_0));
        field!(this, s).write(x);
    }
    pub fn area(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, s).read() * field!(this, s).read();
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Sq>>) {
        let _a0 = _a0.const_cast();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sq::__VTABLE_0));
        field!(this, s).write(field!(_a0, s).read());
    }
}
impl Destructible for Sq {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sq::__VTABLE_0));
        printf!(b"~Sq ");
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn vsum_14(f: Ptr<i8>, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let f: Value<Ptr<i8>> = Rc::new(RefCell::new(f));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut s: i32 = 0;
    'loop_: while ((*f.borrow()).read()) != 0 {
        'for_body: {
            s += if (((*f.borrow()).read()) as i32) == (('d' as i8) as i32) {
                (*ap.borrow_mut()).arg::<i32>()
            } else {
                if (((*f.borrow()).read()) as i32) == (('f' as i8) as i32) {
                    (*ap.borrow_mut()).arg::<f64>() as i32
                } else {
                    (({ (*ap.borrow_mut()).arg::<Ptr<i8>>() })
                        .to_c_string_iterator()
                        .count()) as i32
                }
            };
        }
        (*f.borrow_mut()).prefix_inc();
    }
    return s;
}
thread_local!(
    pub static hits_15: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static jb_16: Value<Box<[__jmp_buf_tag]>> = Rc::new(RefCell::new(
        (0..1)
            .map(|_| <__jmp_buf_tag>::default())
            .collect::<Box<[__jmp_buf_tag]>>(),
    ));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<my_vec_std_basic_string_char__> =
        <Value<my_vec_std_basic_string_char__>>::default();
    let mut _dtor_s = None;
    let k: Value<i32> = Rc::new(RefCell::new(0_i32));
    let f: Value<my_fn_int__int__> = <Value<my_fn_int__int__>>::default();
    let mut _dtor_f = None;
    let g: Value<my_fn_int__int__> = <Value<my_fn_int__int__>>::default();
    let mut _dtor_g = None;
    let big: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let mut _dtor_big = None;
    let h: Value<my_fn_int__int__> = <Value<my_fn_int__int__>>::default();
    let mut _dtor_h = None;
    let t_0: Value<
        my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_,
    > = <Value<
        my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_,
    > as ZeroInitialization>::zero_init();
    let mut _dtor_t_0 = None;
    let __jumps = ::libcc2rs::JumpFrame::new();
    loop {
        match __jumps.run::<()>(||  { goto_block! ( { '__entry: { if __jumps.enters(0) { goto!('__setjmp_1); } { let v : Value<my_vec_Tr_ > = Rc::new(RefCell::new(<my_vec_Tr_ >::default() )) ;
;
let _dtor_v = DestroyGuard::new(&v) ;
;
{ let i : Value<i32 > = Rc::new(RefCell::new(0 )) ;
;
;
'loop_: while   (*i.borrow()) < 5   { 'for_body: {   { my_vec_Tr_::emplace_back_11_int_ref ( LvalueRef::bind(v .as_pointer() ) , LvalueRef ::bind ( i .as_pointer() ) , ) }   ;
} (*i.borrow_mut()) . prefix_inc () ;
} } object!(w, my_vec_Tr_::constructor_3(LvalueRef::bind(v .as_pointer() ))); ;
;
  { my_vec_Tr_::erase ( LvalueRef::bind(w .as_pointer() ) , ( { my_vec_Tr_::begin_15 ( LvalueRef::bind(w .as_pointer() ) , ) } ) . offset ( ( 1 ) as isize ) , ) }   ;
printf!( b"%zu %zu %d %d\n" ,   { my_vec_Tr_::size ( LvalueRef::bind(v .as_pointer() ) , ) }   ,   { my_vec_Tr_::size ( LvalueRef::bind(w .as_pointer() ) , ) }   , field!((  { my_vec_Tr_ :: operator_index ( LvalueRef::bind(w .as_pointer() ) , 1_usize , ) }   ).as_pointer(), id).read() , live_12 .with(|rc| *rc.borrow()) ) ;
throws_13.with(|rc| *rc.borrow_mut() = 3 ) ;
match ::libcc2rs::catch::<()>(&["St9exception", ], ||  { object!(x, my_vec_Tr_::constructor_3(LvalueRef::bind(v .as_pointer() ))); ;
;
printf!( b"no\n" ) ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Err(__caught) => { if let Some(__thrown) = __caught.get::<Ptr< std_exception > >("St9exception") { let e : Ptr< std_exception > = (__thrown ).clone() ;
printf!( b"%s\n" ,   { std_exception::what_virtual ( LvalueRef::bind((e ).clone()) , ) }   ) ;
} else { unreachable!() } } _ => unreachable!(), } ;
throws_13.with(|rc| *rc.borrow_mut() = 0 ) ;
{ temporary!(__tmp_3: Value<my_vec_Tr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_3, my_vec_Tr_::constructor_4(__tmp_3.as_pointer(), RvalueRef::bind(w .as_pointer() )) ); my_vec_Tr_ :: copy_assign ( LvalueRef::bind(v .as_pointer() ) , ParameterObject::bind(__tmp_3.as_pointer()) , ) }   } ;
printf!( b"%zu\n" ,   { my_vec_Tr_::size ( LvalueRef::bind(v .as_pointer() ) , ) }   ) ;
} * s .borrow_mut() = { temporary!(__tmp_5: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_4: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __v: Value<my_vec_std_basic_string_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); my_vec_std_basic_string_char__::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_5 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} , {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"bb" ) ).to_c_bytes(); __bytes.push(0); __bytes} , {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"ccc" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay()  , 3) )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
;
_dtor_s = Some(DestroyGuard::new(&s)) ;
;
  { my_vec_std_basic_string_char__::push_back ( LvalueRef::bind(s .as_pointer() ) , LvalueRef ::bind ( (  { my_vec_std_basic_string_char__ :: operator_index ( LvalueRef::bind(s .as_pointer() ) , 2_usize , ) }   ).as_pointer() ) , ) }   ;
  { my_vec_std_basic_string_char__::push_back ( LvalueRef::bind(s .as_pointer() ) , LvalueRef ::bind ( (  { my_vec_std_basic_string_char__ :: operator_index ( LvalueRef::bind(s .as_pointer() ) , 0_usize , ) }   ).as_pointer() ) , ) }   ;
{ ;
let __begin1 : Value<Ptr< Vec<i8> > > = Rc::new(RefCell::new(  { my_vec_std_basic_string_char__::begin_15 ( LvalueRef::bind(s .as_pointer() ) , ) }   )) ;
;
;
let __end1 : Value<Ptr< Vec<i8> > > = Rc::new(RefCell::new(  { my_vec_std_basic_string_char__::end_16 ( LvalueRef::bind(s .as_pointer() ) , ) }   )) ;
;
;
'loop_: for _ in Iterator::new( (__begin1 .as_pointer() ).bind_lvalue() , (__end1 .as_pointer() ).bind_lvalue_const() ) { let x : Ptr< Vec<i8> > = ( *__begin1.borrow()  ).clone() ;
;
;
printf!( b"%s," ,  x .decay()  ) ;
} } {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"" ) ).to_c_u8_bytes(); __bytes.push(b'\n'); match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() { true => __bytes.len() as i32, false => -1, }} ;
* k .borrow_mut() = 5 ;
;
;
* f .borrow_mut() = { temporary!(__tmp_6: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __v: Value<my_fn_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); my_fn_int__int__::constructor_2_1(__v.as_pointer(), RvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(lambda! ( { let k : Ptr< i32 > = k .as_pointer() ;
} , | mut x : i32 , | -> i32 { return   x + (k.read())   ;
} ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
;
_dtor_f = Some(DestroyGuard::new(&f)) ;
* g .borrow_mut() = <my_fn_int__int__ >::default() ;
;
_dtor_g = Some(DestroyGuard::new(&g)) ;
;
* big .borrow_mut() = vec![   'z' as i8    ; ( 50_usize  ) as usize].iter().cloned().chain(std::iter::once(0)).collect::<Vec<_>>() ;
;
_dtor_big = Some(DestroyGuard::new(&big)) ;
;
{ temporary!(__tmp_8: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_7: Value<my_fn_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_7, my_fn_int__int__::constructor_2_2(__tmp_7.as_pointer(), RvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(lambda! ( { #[guarded] let big : Value<Vec<i8> > = Rc::new(RefCell::new((  *big.borrow()    ).clone())) ;
let k : Value<i32 > = Rc::new(RefCell::new( *k.borrow()  )) ;
let t : Value<Vec<i8> > = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"t" ) ).to_c_bytes(); __bytes.push(0); __bytes} )) ;
} , | mut x : i32 , | -> i32 { return   ( ( ( (  ( *big.borrow()  ).len() - 1  ) as i32 ) + (*k.borrow()) ) + x ) + ( (  ( *t.borrow()  ).len() - 1  ) as i32 )   ;
} ) ))) )) ); assign!(g  = __tmp_7) }   } ;
* h .borrow_mut() = { let __v: Value<my_fn_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); my_fn_int__int__::constructor_3(__v.as_pointer(), LvalueRef::bind(g .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
;
_dtor_h = Some(DestroyGuard::new(&h)) ;
;
assign!(g  = f ) ;
(*k.borrow_mut()) = 6 ;
printf!( b"%d %d %d\n" ,   { my_fn_int__int__ :: operator_call ( LvalueRef::bind(f .as_pointer() ) , 1 , ) }   ,   { my_fn_int__int__ :: operator_call ( LvalueRef::bind(g .as_pointer() ) , 2 , ) }   ,   { my_fn_int__int__ :: operator_call ( LvalueRef::bind(h .as_pointer() ) , 3 , ) }   ) ;
{ temporary!(__tmp_9: Value<my_fn_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_9 = Rc::new(RefCell::new(<my_fn_int__int__ >::default() ))); assign!(g  = __tmp_9) }   } ;
match ::libcc2rs::catch::<()>(&["St9exception", ], ||  { my_fn_int__int__ :: operator_call ( LvalueRef::bind(g .as_pointer() ) , 1 , ) ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Err(__caught) => { if let Some(__thrown) = __caught.get::<Ptr< std_exception > >("St9exception") { let e : Ptr< std_exception > = (__thrown ).clone() ;
printf!( b"%s\n" ,   { std_exception::what_virtual ( LvalueRef::bind((e ).clone()) , ) }   ) ;
} else { unreachable!() } } _ => unreachable!(), } ;
{ object!(a, my_rc_Sq_::constructor_2_1({ let __p = Ptr::alloc(<Sq  as ZeroInitialization>::zero_init()); Sq::constructor_1(__p.clone(), 3_f64 ) ;
__p } )); ;
;
object!(b, my_rc_Shape_::constructor_4_1(LvalueRef::bind(a .as_pointer() ))); ;
let c : Value<my_rc_Shape_ > = Rc::new(RefCell::new(<my_rc_Shape_ >::default() )) ;
;
let _dtor_c = DestroyGuard::new(&c) ;
;
{ temporary!(__tmp_10: Value<my_rc_Shape_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_10, my_rc_Shape_::constructor_3(__tmp_10.as_pointer(), LvalueRef::bind(b .as_pointer() )) ); my_rc_Shape_ :: copy_assign ( LvalueRef::bind(c .as_pointer() ) , ParameterObject::bind(__tmp_10.as_pointer()) , ) }   } ;
printf!( b"%ld %.1f " ,   { my_rc_Sq_::use_ ( LvalueRef::bind(a .as_pointer() ) , ) }   ,   { Shape::area_virtual ( LvalueRef::bind(  { my_rc_Shape_ :: operator_arrow ( LvalueRef::bind(c .as_pointer() ) , ) }   ) , ) }   ) ;
} {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"" ) ).to_c_u8_bytes(); __bytes.push(b'\n'); match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() { true => __bytes.len() as i32, false => -1, }} ;
* t_0 .borrow_mut() = { temporary!(__tmp_11: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __v: Value<my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_::constructor_1(__v.as_pointer(), 1 , ParameterObject::bind(temporary!(__tmp_11 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes} )))) , 2.5_f64 ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
;
_dtor_t_0 = Some(DestroyGuard::new(&t_0)) ;
;
match ((  { get_10 ( LvalueRef ::bind ( field_ptr!(t_0 .as_pointer() , __base_1) ) , ) }   ).as_pointer() ,) { (__tmp_12,) => { {let __s = (Ptr::<i8 >::from_string_literal(b"y" ) ).to_c_bytes(); __tmp_12.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));} } } ;
{ temporary!(__tmp_13: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = t_0 .as_pointer() ; temporary!(__tmp_13 = Rc::new(RefCell::new(lambda! ( Generic , { } , | x_0: LvalueRef<i32 >, x_1: LvalueRef<Vec<i8> >, x_2: LvalueRef<f64 >, | { let x_0 = x_0.as_pointer(); let x_1 = x_1.as_pointer(); let x_2 = x_2.as_pointer(); printf!( b"%zu " , 3 ) ;
{ ;
{ ;
} } ;
} ) ))); my_tup__std_integer_sequence_unsigned_long__0__1__2___int__std_basic_string_char___double_::apply_2_class__lambda_at_handwritten_library_classes_cpp_319_11_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_13.as_pointer() ) , ) }   } ;
printf!( b"%s %g\n" ,  (  { get_10 ( LvalueRef ::bind ( field_ptr!(t_0 .as_pointer() , __base_1) ) , ) }   ).as_pointer() .decay()  ,  (  { get_11 ( LvalueRef ::bind ( field_ptr!(t_0 .as_pointer() , __base_2) ) , ) }   ).as_pointer().read()  ) ;
printf!( b"%d\n" ,   { vsum_14 ( Ptr::<i8 >::from_string_literal(b"dfs" ) , Box::new ( [ ( 3 ) .into() , ( 4.9_f64 ) .into() , ( Ptr::<i8 >::from_string_literal(b"hello" ) ) .into() , ] ) ) }   ) ;
libcc2rs::set_signal_handler( 10  ,  FnPtr::<fn(i32 ,)>::new ( | mut _a0 : i32 , | { { ::libcc2rs::VolatileAccess::new().get ( { (*hits_15.with(Value::clone).borrow_mut()) . prefix_inc () ;
} ) ;
} } )  ) ;
libcc2rs::raise_signal( 10  ) ;
printf!( b"%d\n" ,   ::libcc2rs::VolatileAccess::new().get({ hits_15 .with(|rc| *rc.borrow())  }) as i32   ) ;
} '__setjmp_1: { { let mut r : i32 = __jumps.set(0,   { __cpp2rust_save_mask_0 ( jb_16.with(|v| v.decay()) , 0 , ) }   ) ;
;
;
if   r != 0   { printf!( b"jmp %d\n" , r ) ;
} else {   { longjmp_1 ( jb_16.with(|v| v.decay()) , 3 , ) }   ;
} } } } ) ;
 ::libcc2rs::Flow::Next }) { None => {} Some(::libcc2rs::Flow::Next) => break, _ => unreachable!(), }
    }
    0
}
pub fn current_new_handler_17() -> LvalueRef<FnPtr<fn()>> {
    return LvalueRef::bind(handler_18.with(|v| v.as_pointer()));
}
pub fn get_new_handler_19() -> FnPtr<fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return ({ current_new_handler_17() }).as_pointer().read();
}
pub fn exchange_4(object: LvalueRef<Ptr<Tr>>, value: RvalueRef<AnyPtr>) -> Ptr<Tr> {
    let object = object.as_pointer();
    let value = value.as_pointer();
    let mut old: Ptr<Tr> = object.read();
    object.write(Ptr::<Tr>::null());
    return old;
}
thread_local!(
    static handler_18: Value<FnPtr<fn()>> = Rc::new(RefCell::new(FnPtr::<fn()>::null()));
);
pub fn throwing___throw_bad_alloc_20() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_alloc as ZeroInitialization>::zero_init());
            std_bad_alloc::constructor_1(__p.clone());
            __p
        },
        "std::bad_alloc",
        [
            ("St9bad_alloc", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn throwing_operator_New_3(mut size: usize) -> AnyPtr {
    'loop_: while true {
        let mut p: AnyPtr = if (size >> 47) == 0_usize {
            libcc2rs::c_malloc(if size != 0_usize { size } else { 1_usize })
        } else {
            AnyPtr::default()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: FnPtr<fn()> = { get_new_handler_19() };
        if (handler).is_null() {
            {
                throwing___throw_bad_alloc_20()
            };
        }
        ({ handler.call() });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_init_globals() {
    let _ = N_5.with(|_| ());
    let _ = small_6.with(|_| ());
    let _ = small_7.with(|_| ());
    let _ = live_12.with(|_| ());
    let _ = throws_13.with(|_| ());
    let _ = hits_15.with(|_| ());
    let _ = jb_16.with(|_| ());
}
