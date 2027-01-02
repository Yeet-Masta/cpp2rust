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
        std_logic_error::constructor_3(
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
        std_logic_error::constructor_4(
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct SmallVec_Str__2_ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    buf_: Box<[u8]>,
    #[offset(16)]
    #[byte_size(8)]
    data_: Ptr<Str>,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    cap_: usize,
}
impl SmallVec_Str__2_ {
    fn inline_(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { field!(this, data_).cloned() } == {
            array_field_ptr!(this, buf_).reinterpret_cast::<Str>()
        };
    }
    fn grow(this: LvalueRef<Self>, mut cap: usize) {
        let this = this.as_pointer();
        let mut p: Ptr<Str> = libcc2rs::c_aligned_alloc(
            (8usize) as usize,
            (cap as u64).wrapping_mul(8usize as u64) as usize,
        )
        .reinterpret_cast::<Str>();
        {
            uninitialized_move_1(
                { SmallVec_Str__2_::begin_15(LvalueRef::bind(this.clone())) },
                { SmallVec_Str__2_::end_16(LvalueRef::bind(this.clone())) },
                (p).clone(),
            )
        };
        {
            destroy_2(
                { SmallVec_Str__2_::begin_15(LvalueRef::bind(this.clone())) },
                { SmallVec_Str__2_::end_16(LvalueRef::bind(this.clone())) },
            )
        };
        {
            SmallVec_Str__2_::release(LvalueRef::bind(this.clone()))
        };
        field!(this, data_).write((p).clone());
        field!(this, cap_).write(cap);
    }
    fn release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !({ SmallVec_Str__2_::inline_(LvalueRef::bind(this.clone())) }) {
            libcc2rs::c_free((field!(this, data_).cloned()).to_any());
        }
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, buf_).write((0..16).map(|_| 0_u8).collect::<Box<[u8]>>());
        field!(this, data_).write(array_field_ptr!(this, buf_).reinterpret_cast::<Str>());
        field!(this, size_).write(0_usize);
        field!(this, cap_).write(2_u64 as usize);
    }
    pub fn constructor_2(this: Ptr<Self>, l: ParameterObject<CxxInitializerList<Str>>) {
        let l = l.as_pointer();
        field!(this, buf_).write((0..16).map(|_| 0_u8).collect::<Box<[u8]>>());
        field!(this, data_).write(array_field_ptr!(this, buf_).reinterpret_cast::<Str>());
        field!(this, size_).write(0_usize);
        field!(this, cap_).write(2_u64 as usize);
        {
            let __begin0: Value<Ptr<Str>> =
                Rc::new(RefCell::new({ (*l.upgrade().deref()).begin() }));
            let __end0: Value<Ptr<Str>> = Rc::new(RefCell::new({ (*l.upgrade().deref()).end() }));
            'loop_: for _ in Iterator::new(
                (__begin0.as_pointer()).bind_lvalue(),
                (__end0.as_pointer()).bind_lvalue_const(),
            ) {
                let x: Ptr<Str> = (*__begin0.borrow()).clone();
                {
                    SmallVec_Str__2_::push_back_11(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((x).clone()),
                    )
                };
            }
        }
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<SmallVec_Str__2_>>) {
        let o = o.const_cast();
        field!(this, buf_).write((0..16).map(|_| 0_u8).collect::<Box<[u8]>>());
        field!(this, data_).write(array_field_ptr!(this, buf_).reinterpret_cast::<Str>());
        field!(this, size_).write(0_usize);
        field!(this, cap_).write(2_u64 as usize);
        {
            let __begin0: Value<Ptr<Str>> = Rc::new(RefCell::new({
                SmallVec_Str__2_::begin_17(LvalueRef::bind((o).clone()))
            }));
            let __end0: Value<Ptr<Str>> = Rc::new(RefCell::new({
                SmallVec_Str__2_::end_18(LvalueRef::bind((o).clone()))
            }));
            'loop_: for _ in Iterator::new(
                (__begin0.as_pointer()).bind_lvalue(),
                (__end0.as_pointer()).bind_lvalue_const(),
            ) {
                let x: Ptr<Str> = (*__begin0.borrow()).clone();
                {
                    SmallVec_Str__2_::push_back_11(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((x).clone()),
                    )
                };
            }
        }
    }
    pub fn constructor_4(this: Ptr<Self>, o: RvalueRef<SmallVec_Str__2_>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let o = o.as_pointer();
        field!(this, buf_).write((0..16).map(|_| 0_u8).collect::<Box<[u8]>>());
        field!(this, data_).write(array_field_ptr!(this, buf_).reinterpret_cast::<Str>());
        field!(this, size_).write(0_usize);
        field!(this, cap_).write(2_u64 as usize);
        if { SmallVec_Str__2_::inline_(LvalueRef::bind((o).clone())) } {
            {
                uninitialized_move_1(
                    { SmallVec_Str__2_::begin_15(LvalueRef::bind((o).clone())) },
                    { SmallVec_Str__2_::end_16(LvalueRef::bind((o).clone())) },
                    field!(this, data_).cloned(),
                )
            };
            field!(this, size_).write(field!(o, size_).read());
            {
                SmallVec_Str__2_::clear(LvalueRef::bind((o).clone()))
            };
        } else {
            {
                temporary!(__tmp_0: Value<Ptr< Str > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = {
                    temporary!(
                        __tmp_0 = Rc::new(RefCell::new(
                            array_field_ptr!(o, buf_).reinterpret_cast::<Str>()
                        ))
                    );
                    exchange_3(
                        LvalueRef::bind(field_ptr!(o, data_)),
                        RvalueRef::bind(__tmp_0.as_pointer()),
                    )
                };
                field!(this, data_).write(__rhs)
            };
            {
                temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = ({
                    temporary!(__tmp_1 = Rc::new(RefCell::new(0)));
                    exchange_4(
                        LvalueRef::bind((field_ptr!(o, size_)).reinterpret_cast::<u64>()),
                        RvalueRef::bind(__tmp_1.as_pointer()),
                    )
                }) as usize;
                field!(this, size_).write(__rhs)
            };
            {
                temporary!(__tmp_2: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = ({
                    temporary!(__tmp_2 = Rc::new(RefCell::new(2_u64)));
                    exchange_5(
                        LvalueRef::bind((field_ptr!(o, cap_)).reinterpret_cast::<u64>()),
                        RvalueRef::bind(__tmp_2.as_pointer()),
                    )
                }) as usize;
                field!(this, cap_).write(__rhs)
            };
        }
    }
    pub fn copy_assign(
        this: LvalueRef<Self>,
        o: ParameterObject<SmallVec_Str__2_>,
    ) -> LvalueRef<SmallVec_Str__2_> {
        let o = o.as_pointer();
        let this = this.as_pointer();
        {
            <SmallVec_Str__2_ as Destructible>::destroy(LvalueRef::bind(this.clone()))
        };
        {
            let __p = ((this).to_any()).reinterpret_cast::<SmallVec_Str__2_>();
            SmallVec_Str__2_::constructor_4(__p.clone(), RvalueRef::bind((o).clone()));
            __p
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back_11(this: LvalueRef<Self>, x: LvalueRef<Const<Str>>) {
        let this = this.as_pointer();
        let x = x.const_cast();
        {
            SmallVec_Str__2_::emplace_back_10_const_struct_Str_ref(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((x).clone()),
            )
        };
    }
    pub fn push_back_12(this: LvalueRef<Self>, x: RvalueRef<Str>) {
        let this = this.as_pointer();
        let x = x.as_pointer();
        {
            SmallVec_Str__2_::emplace_back_10_struct_Str(
                LvalueRef::bind(this.clone()),
                RvalueRef::bind((x).clone()),
            )
        };
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            <Str as Destructible>::destroy(LvalueRef::bind(
                field!(this, data_).cloned().offset(
                    (field!(this, size_).with_mut(|__v| __v.prefix_dec().clone())) as isize,
                ),
            ))
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() != 0 {
            {
                SmallVec_Str__2_::pop_back(LvalueRef::bind(this.clone()))
            };
        }
    }
    pub fn begin_15(this: LvalueRef<Self>) -> Ptr<Str> {
        let this = this.as_pointer();
        return field!(this, data_).cloned();
    }
    pub fn end_16(this: LvalueRef<Self>) -> Ptr<Str> {
        let this = this.as_pointer();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    pub fn begin_17(this: LvalueRef<Const<Self>>) -> Ptr<Str> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end_18(this: LvalueRef<Const<Self>>) -> Ptr<Str> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    pub fn operator_index(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Str> {
        let this = this.as_pointer();
        if i >= field!(this, size_).read() {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_out_of_range as ZeroInitialization>::zero_init());
                    std_out_of_range::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"SmallVec"),
                    );
                    __p
                },
                "std::out_of_range",
                [
                    ("St12out_of_range", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize));
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn is_inline(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { SmallVec_Str__2_::inline_(LvalueRef::bind(this.clone())) };
    }
    pub fn emplace_back_10_const_char__ref_arr3arr(
        this: LvalueRef<Self>,
        a: Ptr<i8>,
    ) -> LvalueRef<Str> {
        let this = this.as_pointer();
        if field!(this, size_).read() == field!(this, cap_).read() {
            {
                SmallVec_Str__2_::grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, cap_).read()).wrapping_mul(2_usize),
                )
            };
        }
        return LvalueRef::bind({
            let __p = ((field!(this, data_)
                .cloned()
                .offset((field!(this, size_).with_mut(|__v| __v.postfix_inc())) as isize))
            .to_any())
            .reinterpret_cast::<Str>();
            Str::constructor_1(__p.clone(), (a).clone());
            __p
        });
    }
    pub fn emplace_back_10_const_struct_Str_ref(
        this: LvalueRef<Self>,
        a: LvalueRef<Const<Str>>,
    ) -> LvalueRef<Str> {
        let this = this.as_pointer();
        let a = a.const_cast();
        if field!(this, size_).read() == field!(this, cap_).read() {
            {
                SmallVec_Str__2_::grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, cap_).read()).wrapping_mul(2_usize),
                )
            };
        }
        return LvalueRef::bind({
            let __p = ((field!(this, data_)
                .cloned()
                .offset((field!(this, size_).with_mut(|__v| __v.postfix_inc())) as isize))
            .to_any())
            .reinterpret_cast::<Str>();
            Str::constructor_2(__p.clone(), LvalueRef::bind((a).clone()));
            __p
        });
    }
    pub fn emplace_back_10_struct_Str(this: LvalueRef<Self>, a: RvalueRef<Str>) -> LvalueRef<Str> {
        let this = this.as_pointer();
        let a = a.as_pointer();
        if field!(this, size_).read() == field!(this, cap_).read() {
            {
                SmallVec_Str__2_::grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, cap_).read()).wrapping_mul(2_usize),
                )
            };
        }
        return LvalueRef::bind({
            let __p = ((field!(this, data_)
                .cloned()
                .offset((field!(this, size_).with_mut(|__v| __v.postfix_inc())) as isize))
            .to_any())
            .reinterpret_cast::<Str>();
            Str::constructor_3(__p.clone(), RvalueRef::bind((a).clone()));
            __p
        });
    }
}
impl Destructible for SmallVec_Str__2_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            SmallVec_Str__2_::clear(LvalueRef::bind(this.clone()))
        };
        {
            SmallVec_Str__2_::release(LvalueRef::bind(this.clone()))
        };
    }
}
impl CopyAssignable for SmallVec_Str__2_ {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            SmallVec_Str__2_::constructor_3(LvalueRef::bind(src.const_cast()))
        );
        SmallVec_Str__2_::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
impl MoveAssignable for SmallVec_Str__2_ {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            SmallVec_Str__2_::constructor_4(RvalueRef::bind(src.as_pointer()))
        );
        SmallVec_Str__2_::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Hook {
    #[offset(0)]
    #[byte_size(8)]
    pub prev: Ptr<Hook>,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Hook>,
}
impl Hook {
    pub fn link(this: LvalueRef<Self>, mut at: Ptr<Hook>) {
        let this = this.as_pointer();
        field!(this, prev).write(field!(at, prev).cloned());
        field!(this, next).write((at).clone());
        let __rhs = {
            match ({ (this).clone() }, {
                field_ptr!(field!(this, next).cloned(), prev)
            }) {
                (__tmp_3, __tmp_4) => __tmp_4.with_mut(|__tmp_4| {
                    (*__tmp_4) = __tmp_3;
                    (*__tmp_4).clone()
                }),
            }
        };
        field!(field!(this, prev).cloned(), next).write(__rhs);
    }
    pub fn unlink(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, prev).cloned(), next).write(field!(this, next).cloned());
        field!(field!(this, next).cloned(), prev).write(field!(this, prev).cloned());
        let __rhs = {
            field!(this, next).write((this).clone());
            field!(this, next).cloned()
        };
        field!(this, prev).write(__rhs);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, prev).write((this).clone());
        field!(this, next).write((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct Job {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Hook,
    #[offset(16)]
    pub id: i32,
}
impl Job {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        Hook::constructor_1(field_ptr!(this, __base));
        field!(this, id).write(i);
    }
}
impl Destructible for Job {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            Hook::unlink(LvalueRef::bind(field_ptr!(this, __base)))
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct IList_Job__It {
    #[offset(0)]
    #[byte_size(8)]
    pub h: Ptr<Hook>,
}
impl IList_Job__It {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Job> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (field!(this, h).cloned())
                .map_non_null(|__p| __p.derived_ptr::<Job>(offset_of_field!(Job, __base))),
        );
    }
    pub fn operator_inc(this: LvalueRef<Self>) -> LvalueRef<IList_Job__It> {
        let this = this.as_pointer();
        field!(this, h).write(field!(field!(this, h).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_ne(this: LvalueRef<Const<Self>>, mut o: IList_Job__It) -> bool {
        let this = this.const_cast();
        return { field!(this, h).cloned() } != { (o.h).clone() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct IList_Job_ {
    #[offset(0)]
    #[byte_size(16)]
    head_: Hook,
}
impl IList_Job_ {
    pub fn push(this: LvalueRef<Self>, t: LvalueRef<Job>) {
        let this = this.as_pointer();
        let t = t.as_pointer();
        {
            Hook::link(
                LvalueRef::bind(field_ptr!(t, __base)),
                field_ptr!(this, head_),
            )
        };
    }
    pub fn begin(this: LvalueRef<Self>) -> IList_Job__It {
        let this = this.as_pointer();
        return IList_Job__It {
            h: field!(field!(this, head_), next).cloned(),
        };
    }
    pub fn end(this: LvalueRef<Self>) -> IList_Job__It {
        let this = this.as_pointer();
        return IList_Job__It {
            h: (field_ptr!(this, head_)),
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Hook::constructor_1(field_ptr!(this, head_));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(24)]
pub struct Arena_Job__3__Slot {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(24)]
    __bytes: Box<[u8]>,
}
impl Arena_Job__3__Slot {
    pub fn next(this: Ptr<Self>) -> Ptr<Ptr<Arena_Job__3__Slot>> {
        this.reinterpret_cast()
    }
    pub fn mem(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(88)]
pub struct Arena_Job__3_ {
    #[offset(0)]
    #[byte_size(72)]
    #[array_len(3)]
    slots_: Box<[Arena_Job__3__Slot]>,
    #[offset(72)]
    #[byte_size(8)]
    free_: Ptr<Arena_Job__3__Slot>,
    #[offset(80)]
    used_: i32,
}
impl Arena_Job__3_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, slots_).write(
            (0..3)
                .map(|_| <Arena_Job__3__Slot>::default())
                .collect::<Box<[Arena_Job__3__Slot]>>(),
        );
        field!(this, free_).write(Ptr::<Arena_Job__3__Slot>::null());
        field!(this, used_).write(0);
        {
            let __begin0: Value<Ptr<Arena_Job__3__Slot>> =
                Rc::new(RefCell::new(array_field_ptr!(this, slots_)));
            let __end0: Value<Ptr<Arena_Job__3__Slot>> = Rc::new(RefCell::new(
                array_field_ptr!(this, slots_).offset((3_i64) as isize),
            ));
            'loop_: for _ in Iterator::new(
                (__begin0.as_pointer()).bind_lvalue(),
                (__end0.as_pointer()).bind_lvalue_const(),
            ) {
                let s: Ptr<Arena_Job__3__Slot> = (*__begin0.borrow()).clone();
                Arena_Job__3__Slot::next(s.clone()).write(field!(this, free_).cloned());
                field!(this, free_).write((s).clone());
            }
        }
    }
    pub fn drop(this: LvalueRef<Self>, mut t: Ptr<Job>) {
        let this = this.as_pointer();
        {
            <Job as Destructible>::destroy(LvalueRef::bind((t).clone()))
        };
        let mut s: Ptr<Arena_Job__3__Slot> = t.reinterpret_cast::<Arena_Job__3__Slot>();
        Arena_Job__3__Slot::next(s.clone()).write(field!(this, free_).cloned());
        field!(this, free_).write((s).clone());
        field!(this, used_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn used(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, used_).read();
    }
    pub fn make_2_int_ref(this: LvalueRef<Self>, a: LvalueRef<i32>) -> Ptr<Job> {
        let this = this.as_pointer();
        let a = a.as_pointer();
        if !(!(field!(this, free_).cloned()).is_null()) {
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
        let mut s: Ptr<Arena_Job__3__Slot> = field!(this, free_).cloned();
        field!(this, free_).write(Arena_Job__3__Slot::next(s.clone()).read());
        field!(this, used_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __p = ((Arena_Job__3__Slot::mem(s.clone())).to_any()).reinterpret_cast::<Job>();
            Job::constructor_1(__p.clone(), a.read());
            __p
        };
    }
    pub fn make_2_int(this: LvalueRef<Self>, a: RvalueRef<i32>) -> Ptr<Job> {
        let this = this.as_pointer();
        let a = a.as_pointer();
        if !(!(field!(this, free_).cloned()).is_null()) {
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
        let mut s: Ptr<Arena_Job__3__Slot> = field!(this, free_).cloned();
        field!(this, free_).write(Arena_Job__3__Slot::next(s.clone()).read());
        field!(this, used_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __p = ((Arena_Job__3__Slot::mem(s.clone())).to_any()).reinterpret_cast::<Job>();
            Job::constructor_1(__p.clone(), a.read());
            __p
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct Str {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i8>,
}
impl Str {
    pub fn constructor_1(this: Ptr<Self>, mut s: Ptr<i8>) {
        field!(this, p).write(libcc2rs::c_strdup((s).clone()));
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Str>>) {
        let o = o.const_cast();
        Str::constructor_1(this.clone(), field!(o, p).cloned());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Str>) {
        let o = o.as_pointer();
        field!(this, p).write({ temporary!(__tmp_5: Value<AnyPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_5 = Rc::new(RefCell::new(Ptr::<()>::null().to_any() ))); exchange_6 ( LvalueRef ::bind ( field_ptr!(o , p) ) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , ) }   } );
    }
    pub fn copy_assign(this: LvalueRef<Self>, o: ParameterObject<Str>) -> LvalueRef<Str> {
        let o = o.as_pointer();
        let this = this.as_pointer();
        swap(
            (field_ptr!(this, p)).bind_lvalue(),
            (field_ptr!(o, p)).bind_lvalue(),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for Str {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_free((field!(this, p).cloned()).to_any());
    }
}
impl CopyAssignable for Str {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(__o, Str::constructor_2(LvalueRef::bind(src.const_cast())));
        Str::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
impl MoveAssignable for Str {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(__o, Str::constructor_3(RvalueRef::bind(src.as_pointer())));
        Str::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, SmallVec_Str__2_, |v| {
        temporary!(__tmp_7: Value<Box<[ Str ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_6: Value<CxxInitializerList<Str> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        SmallVec_Str__2_::constructor_2(
            v.clone(),
            ParameterObject::bind(temporary!(
                __tmp_6 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_7, {
                        let mut _elements = ::libcc2rs::ElementsGuard::new({
                            let __first = __tmp_7.as_pointer().decay().offset(0);
                            move |__i| {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(
                                    __first.offset(__i),
                                ));
                            }
                        });
                        Str::constructor_1(
                            __tmp_7.as_pointer().decay().offset(0),
                            Ptr::<i8>::from_string_literal(b"a"),
                        );
                        _elements.constructed();
                        Str::constructor_1(
                            __tmp_7.as_pointer().decay().offset(1),
                            Ptr::<i8>::from_string_literal(b"b"),
                        );
                        _elements.constructed();
                    })
                    .decay(),
                    2
                )))
            )),
        )
    });
    printf!(
        b"%d ",
        ({ SmallVec_Str__2_::is_inline(LvalueRef::bind(v.as_pointer()),) }) as i32
    );
    {
        temporary!(__tmp_8: Value<Str > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = v.as_pointer();
            temporary!(
                __tmp_8,
                Str::constructor_1(__tmp_8.as_pointer(), Ptr::<i8>::from_string_literal(b"c"))
            );
            SmallVec_Str__2_::push_back_12(
                LvalueRef::bind(__object),
                RvalueRef::bind(__tmp_8.as_pointer()),
            )
        }
    };
    {
        SmallVec_Str__2_::emplace_back_10_const_char__ref_arr3arr(
            LvalueRef::bind(v.as_pointer()),
            Ptr::<i8>::from_string_literal(b"dd"),
        )
    };
    object!(
        w,
        SmallVec_Str__2_::constructor_3(LvalueRef::bind(v.as_pointer()))
    );
    object!(
        m,
        SmallVec_Str__2_::constructor_4(RvalueRef::bind(v.as_pointer()))
    );
    printf!(
        b"%d %zu %zu\n",
        ({ SmallVec_Str__2_::is_inline(LvalueRef::bind(m.as_pointer()),) }) as i32,
        { SmallVec_Str__2_::size(LvalueRef::bind(m.as_pointer()),) },
        { SmallVec_Str__2_::size(LvalueRef::bind(v.as_pointer()),) }
    );
    {
        temporary!(__tmp_9: Value<SmallVec_Str__2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_9,
                SmallVec_Str__2_::constructor_3(
                    __tmp_9.as_pointer(),
                    LvalueRef::bind(w.as_pointer())
                )
            );
            SmallVec_Str__2_::copy_assign(
                LvalueRef::bind(v.as_pointer()),
                ParameterObject::bind(__tmp_9.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_10: Value<Str > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_10,
                Str::constructor_1(__tmp_10.as_pointer(), Ptr::<i8>::from_string_literal(b"zz"))
            );
            Str::copy_assign(
                LvalueRef::bind(
                    ({
                        SmallVec_Str__2_::operator_index(LvalueRef::bind(v.as_pointer()), 1_usize)
                    })
                    .as_pointer(),
                ),
                ParameterObject::bind(__tmp_10.as_pointer()),
            )
        }
    };
    {
        let __begin1: Value<Ptr<Str>> = Rc::new(RefCell::new({
            SmallVec_Str__2_::begin_15(LvalueRef::bind(v.as_pointer()))
        }));
        let __end1: Value<Ptr<Str>> = Rc::new(RefCell::new({
            SmallVec_Str__2_::end_16(LvalueRef::bind(v.as_pointer()))
        }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let s: Ptr<Str> = (*__begin1.borrow()).clone();
            printf!(b"%s ", field!(s, p).cloned());
        }
    }
    object!(one, SmallVec_Str__2_, |one| {
        temporary!(__tmp_12: Value<Box<[ Str ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_11: Value<CxxInitializerList<Str> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        SmallVec_Str__2_::constructor_2(
            one.clone(),
            ParameterObject::bind(temporary!(
                __tmp_11 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_12, {
                        let mut _elements = ::libcc2rs::ElementsGuard::new({
                            let __first = __tmp_12.as_pointer().decay().offset(0);
                            move |__i| {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(
                                    __first.offset(__i),
                                ));
                            }
                        });
                        Str::constructor_1(
                            __tmp_12.as_pointer().decay().offset(0),
                            Ptr::<i8>::from_string_literal(b"q"),
                        );
                        _elements.constructed();
                    })
                    .decay(),
                    1
                )))
            )),
        )
    });
    {
        temporary!(__tmp_13: Value<SmallVec_Str__2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_13,
                SmallVec_Str__2_::constructor_4(
                    __tmp_13.as_pointer(),
                    RvalueRef::bind(one.as_pointer())
                )
            );
            SmallVec_Str__2_::copy_assign(
                LvalueRef::bind(v.as_pointer()),
                ParameterObject::bind(__tmp_13.as_pointer()),
            )
        }
    };
    printf!(
        b"| %zu %s\n",
        { SmallVec_Str__2_::size(LvalueRef::bind(v.as_pointer()),) },
        field!(
            ({ SmallVec_Str__2_::operator_index(LvalueRef::bind(v.as_pointer()), 0_usize,) })
                .as_pointer(),
            p
        )
        .cloned()
    );
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || {
        SmallVec_Str__2_::operator_index(LvalueRef::bind(v.as_pointer()), 7_usize);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                let e: Ptr<std_out_of_range> = (__thrown).clone();
                printf!(b"%s\n", {
                    std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(a, Arena_Job__3_::constructor_1());
    object!(l, IList_Job_::constructor_1());
    let mut j: [Ptr<Job>; 3] = std::array::from_fn::<_, 3, _>(|_| Ptr::<Job>::null());
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while (*i.borrow()) < 3 {
            'for_body: {
                {
                    IList_Job_::push(
                        LvalueRef::bind(l.as_pointer()),
                        LvalueRef::bind({
                            {
                                let __rhs = {
                                    Arena_Job__3_::make_2_int_ref(
                                        LvalueRef::bind(a.as_pointer()),
                                        LvalueRef::bind(i.as_pointer()),
                                    )
                                };
                                j[(*i.borrow()) as usize] = __rhs;
                                (j[(*i.borrow()) as usize]).clone()
                            }
                        }),
                    )
                };
            }
            (*i.borrow_mut()).prefix_inc();
        }
    }
    match ::libcc2rs::catch::<()>(&["St9bad_alloc"], || {
        {
            temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_14 = Rc::new(RefCell::new(9)));
                Arena_Job__3_::make_2_int(
                    LvalueRef::bind(a.as_pointer()),
                    RvalueRef::bind(__tmp_14.as_pointer()),
                )
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                printf!(b"full %d\n", {
                    Arena_Job__3_::used(LvalueRef::bind(a.as_pointer()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        Arena_Job__3_::drop(LvalueRef::bind(a.as_pointer()), (j[(1) as usize]).clone())
    };
    {
        temporary!(__tmp_15: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            IList_Job_::push(
                LvalueRef::bind(l.as_pointer()),
                LvalueRef::bind({
                    temporary!(__tmp_15 = Rc::new(RefCell::new(7)));
                    Arena_Job__3_::make_2_int(
                        LvalueRef::bind(a.as_pointer()),
                        RvalueRef::bind(__tmp_15.as_pointer()),
                    )
                }),
            )
        }
    };
    {
        let __begin1: Value<IList_Job__It> = Rc::new(RefCell::new({
            IList_Job_::begin(LvalueRef::bind(l.as_pointer()))
        }));
        let __end1: Value<IList_Job__It> = Rc::new(RefCell::new({
            IList_Job_::end(LvalueRef::bind(l.as_pointer()))
        }));
        'loop_: while {
            IList_Job__It::operator_ne(LvalueRef::bind(__begin1.as_pointer()), {
                (*__end1.borrow()).clone()
            })
        } {
            'for_body: {
                let x: Ptr<Job> =
                    ({ IList_Job__It::operator_deref(LvalueRef::bind(__begin1.as_pointer())) })
                        .as_pointer();
                printf!(b"%d ", field!(x, id).read());
            }
            IList_Job__It::operator_inc(LvalueRef::bind(__begin1.as_pointer()));
        }
    }
    printf!(b"%d\n", {
        Arena_Job__3_::used(LvalueRef::bind(a.as_pointer()))
    });
    0
}
pub fn raw_address_7(object: LvalueRef<Str>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn destroy_object_8(mut location: Ptr<Str>) {
    {
        {
            <Str as Destructible>::destroy(LvalueRef::bind((location).clone()))
        };
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(24)]
pub struct cpp2rust_library_ConstructedRange_Str_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub first: Ptr<Str>,
    #[offset(8)]
    #[byte_size(8)]
    pub current: Ptr<Ptr<Str>>,
    #[offset(16)]
    pub done: bool,
}
impl cpp2rust_library_ConstructedRange_Str_ptr_ {
    pub fn constructor_1(this: Ptr<Self>, current: LvalueRef<Ptr<Str>>) {
        let current = current.as_pointer();
        field!(this, first).write(current.read());
        field!(this, current).write((current).clone());
        field!(this, done).write(false);
    }
}
impl Destructible for cpp2rust_library_ConstructedRange_Str_ptr_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !(field!(this, done).read()) {
            'loop_: while { field!(this, first).cloned() } != {
                field!(this, current).cloned().read()
            } {
                'for_body: {
                    {
                        destroy_object_8(field!(this, first).cloned())
                    };
                }
                field!(this, first).with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
        }
    }
}
pub fn uninitialized_move_1(mut first: Ptr<Str>, mut last: Ptr<Str>, result: Ptr<Str>) -> Ptr<Str> {
    let result: Value<Ptr<Str>> = Rc::new(RefCell::new(result));
    object!(
        constructed,
        cpp2rust_library_ConstructedRange_Str_ptr_::constructor_1(LvalueRef::bind(
            result.as_pointer()
        ))
    );
    'loop_: while { (first).clone() } != { (last).clone() } {
        'for_body: {
            {
                let __p = ({ raw_address_7(LvalueRef::bind({ (*result.borrow()).clone() })) })
                    .reinterpret_cast::<Str>();
                Str::constructor_3(__p.clone(), RvalueRef::bind((first).clone()));
                __p
            };
        }
        {
            (*result.borrow_mut()).prefix_inc();
            &(first.prefix_inc())
        };
    }
    (*constructed.borrow_mut()).done = true;
    return (*result.borrow()).clone();
}
pub fn destroy_2(mut first: Ptr<Str>, mut last: Ptr<Str>) {
    'loop_: while { (first).clone() } != { (last).clone() } {
        'for_body: {
            {
                destroy_object_8((first).clone())
            };
        }
        first.prefix_inc();
    }
}
pub fn exchange_3(object: LvalueRef<Ptr<Str>>, value: RvalueRef<Ptr<Str>>) -> Ptr<Str> {
    let object = object.as_pointer();
    let value = value.as_pointer();
    let mut old: Ptr<Str> = object.read();
    object.write(value.read());
    return old;
}
pub fn exchange_4(object: LvalueRef<u64>, value: RvalueRef<i32>) -> u64 {
    let object = object.as_pointer();
    let value = value.as_pointer();
    let mut old: u64 = object.read();
    object.write((value.read()) as u64);
    return old;
}
pub fn exchange_5(object: LvalueRef<u64>, value: RvalueRef<u64>) -> u64 {
    let object = object.as_pointer();
    let value = value.as_pointer();
    let mut old: u64 = object.read();
    object.write(value.read());
    return old;
}
pub fn exchange_6(object: LvalueRef<Ptr<i8>>, value: RvalueRef<AnyPtr>) -> Ptr<i8> {
    let object = object.as_pointer();
    let value = value.as_pointer();
    let mut old: Ptr<i8> = object.read();
    object.write(Ptr::<i8>::null());
    return old;
}
pub fn __cpp2rust_init_globals() {}
