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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<Const<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<i8>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write({
            std_basic_string_view_char__std_char_traits_char__::__length((chars).clone())
        });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        if pos > field!(this, size_).read() {
            {
                throwing___throw_out_of_range_2(Ptr::<i8>::from_string_literal(
                    b"basic_string_view::substr",
                ))
            };
        }
        return {
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                __v.as_pointer(),
                field!(this, data_).cloned().offset((pos) as isize),
                if n < (field!(this, size_).read()).wrapping_sub(pos) {
                    n
                } else {
                    (field!(this, size_).read()).wrapping_sub(pos)
                },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_0: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_0 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_3(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_0.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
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
pub struct std_length_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_length_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_length_error>(c"St12length_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_length_error>() {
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
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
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
impl std_length_error {
    fn delete_virtual(__p: Ptr<std_length_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_length_error {
    fn destroy_virtual(this: LvalueRef<std_length_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_length_error {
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
            .write(VPtr::new(&std_length_error::__VTABLE_0));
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
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_length_error>>) {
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
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_length_error>) {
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
            .write(VPtr::new(&std_length_error::__VTABLE_0));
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
impl Name {
    pub fn construct_1(this: Ptr<Self>) {
        field!(this, __base).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_2(this: Ptr<Self>, a: LvalueRef<CxxAllocator<i8>>) {
        let a = a.as_pointer();
        field!(this, __base).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_3(this: Ptr<Self>, a: LvalueRef<Const<Vec<i8>>>) {
        let a = a.const_cast();
        field!(this, __base).write((*a.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_4(this: Ptr<Self>, a_0: LvalueRef<Const<Vec<i8>>>, a_1: RvalueRef<i32>) {
        let a_0 = a_0.const_cast();
        let a_1 = a_1.as_pointer();
        {
            temporary!(__tmp_1: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_1 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_5(
                    field_ptr!(this, __base),
                    LvalueRef::bind((a_0).clone()),
                    (a_1.read()) as usize,
                    LvalueRef::bind(__tmp_1.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_5(
        this: Ptr<Self>,
        a_0: LvalueRef<Const<Vec<i8>>>,
        a_1: RvalueRef<i32>,
        a_2: LvalueRef<CxxAllocator<i8>>,
    ) {
        let a_0 = a_0.const_cast();
        let a_1 = a_1.as_pointer();
        let a_2 = a_2.as_pointer();
        {
            basic_string_construct_5(
                field_ptr!(this, __base),
                LvalueRef::bind((a_0).clone()),
                (a_1.read()) as usize,
                LvalueRef::bind((a_2).clone()),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_6(
        this: Ptr<Self>,
        a_0: LvalueRef<Const<Vec<i8>>>,
        a_1: RvalueRef<i32>,
        a_2: RvalueRef<i32>,
    ) {
        let a_0 = a_0.const_cast();
        let a_1 = a_1.as_pointer();
        let a_2 = a_2.as_pointer();
        {
            basic_string_construct_6(
                field_ptr!(this, __base),
                LvalueRef::bind((a_0).clone()),
                (a_1.read()) as usize,
                (a_2.read()) as usize,
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_7(
        this: Ptr<Self>,
        a_0: LvalueRef<Const<Vec<i8>>>,
        a_1: RvalueRef<i32>,
        a_2: RvalueRef<i32>,
        a_3: LvalueRef<CxxAllocator<i8>>,
    ) {
        let a_0 = a_0.const_cast();
        let a_1 = a_1.as_pointer();
        let a_2 = a_2.as_pointer();
        let a_3 = a_3.as_pointer();
        {
            basic_string_construct_7(
                field_ptr!(this, __base),
                LvalueRef::bind((a_0).clone()),
                (a_1.read()) as usize,
                (a_2.read()) as usize,
                LvalueRef::bind((a_3).clone()),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_8(this: Ptr<Self>, a_0: Ptr<i8>, a_1: RvalueRef<i32>) {
        let a_1 = a_1.as_pointer();
        field!(this, __base).write({
            let mut __tmp_2 = { (a_1.read()) as usize };
            let mut __v = Vec::with_capacity((__tmp_2) + 1);
            (a_0).with_slice(__tmp_2, |__s| __v.extend_from_slice(__s));
            __v.push(0);
            __v
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_9(
        this: Ptr<Self>,
        a_0: Ptr<i8>,
        a_1: RvalueRef<i32>,
        a_2: LvalueRef<CxxAllocator<i8>>,
    ) {
        let a_1 = a_1.as_pointer();
        let a_2 = a_2.as_pointer();
        field!(this, __base).write({
            let mut __tmp_3 = { (a_1.read()) as usize };
            let mut __v = Vec::with_capacity((__tmp_3) + 1);
            (a_0).with_slice(__tmp_3, |__s| __v.extend_from_slice(__s));
            __v.push(0);
            __v
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_10(this: Ptr<Self>, a_0: Ptr<i8>, a_1: LvalueRef<CxxAllocator<i8>>) {
        let a_1 = a_1.as_pointer();
        field!(this, __base).write({
            let mut __bytes = (a_0).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_11(this: Ptr<Self>, a_0: RvalueRef<i32>, a_1: RvalueRef<i8>) {
        let a_0 = a_0.as_pointer();
        let a_1 = a_1.as_pointer();
        {
            temporary!(__tmp_4: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_4 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_basic_string_construct_8(
                    field_ptr!(this, __base),
                    (a_0.read()) as usize,
                    a_1.read(),
                    LvalueRef::bind(__tmp_4.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_12(
        this: Ptr<Self>,
        a_0: RvalueRef<i32>,
        a_1: RvalueRef<i8>,
        a_2: LvalueRef<CxxAllocator<i8>>,
    ) {
        let a_0 = a_0.as_pointer();
        let a_1 = a_1.as_pointer();
        let a_2 = a_2.as_pointer();
        {
            throwing_basic_string_construct_8(
                field_ptr!(this, __base),
                (a_0.read()) as usize,
                a_1.read(),
                LvalueRef::bind((a_2).clone()),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_13(
        this: Ptr<Self>,
        a_0: RvalueRef<RandomAccessIterator<i8>>,
        a_1: RvalueRef<RandomAccessIterator<i8>>,
    ) {
        let a_0 = a_0.as_pointer();
        let a_1 = a_1.as_pointer();
        {
            temporary!(__tmp_5: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_7: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_5,
                    Constructor::construct(__tmp_5.as_pointer(), (((a_0).clone()).bind_rvalue(),))
                );
                temporary!(
                    __tmp_6,
                    Constructor::construct(__tmp_6.as_pointer(), (((a_1).clone()).bind_rvalue(),))
                );
                temporary!(__tmp_7 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_9(
                    field_ptr!(this, __base),
                    ParameterObject::bind(__tmp_5.as_pointer()),
                    ParameterObject::bind(__tmp_6.as_pointer()),
                    LvalueRef::bind(__tmp_7.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_14(
        this: Ptr<Self>,
        a_0: RvalueRef<RandomAccessIterator<i8>>,
        a_1: RvalueRef<RandomAccessIterator<i8>>,
        a_2: LvalueRef<CxxAllocator<i8>>,
    ) {
        let a_0 = a_0.as_pointer();
        let a_1 = a_1.as_pointer();
        let a_2 = a_2.as_pointer();
        {
            temporary!(__tmp_8: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_8,
                    Constructor::construct(__tmp_8.as_pointer(), (((a_0).clone()).bind_rvalue(),))
                );
                temporary!(
                    __tmp_9,
                    Constructor::construct(__tmp_9.as_pointer(), (((a_1).clone()).bind_rvalue(),))
                );
                basic_string_construct_9(
                    field_ptr!(this, __base),
                    ParameterObject::bind(__tmp_8.as_pointer()),
                    ParameterObject::bind(__tmp_9.as_pointer()),
                    LvalueRef::bind((a_2).clone()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_15(this: Ptr<Self>, a: RvalueRef<CxxInitializerList<i8>>) {
        let a = a.as_pointer();
        {
            temporary!(__tmp_10: Value<CxxInitializerList<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_11: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_10 = Rc::new(RefCell::new((*a.upgrade().deref()).clone())));
                temporary!(__tmp_11 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_10(
                    field_ptr!(this, __base),
                    ParameterObject::bind(__tmp_10.as_pointer()),
                    LvalueRef::bind(__tmp_11.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_16(
        this: Ptr<Self>,
        a_0: RvalueRef<CxxInitializerList<i8>>,
        a_1: LvalueRef<CxxAllocator<i8>>,
    ) {
        let a_0 = a_0.as_pointer();
        let a_1 = a_1.as_pointer();
        {
            temporary!(__tmp_12: Value<CxxInitializerList<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_12 = Rc::new(RefCell::new((*a_0.upgrade().deref()).clone())));
                basic_string_construct_10(
                    field_ptr!(this, __base),
                    ParameterObject::bind(__tmp_12.as_pointer()),
                    LvalueRef::bind((a_1).clone()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_17(
        this: Ptr<Self>,
        a_0: LvalueRef<Const<Vec<i8>>>,
        a_1: LvalueRef<CxxAllocator<i8>>,
    ) {
        let a_0 = a_0.const_cast();
        let a_1 = a_1.as_pointer();
        field!(this, __base).write((*a_0.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_18(
        this: Ptr<Self>,
        a: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) {
        let a = a.as_pointer();
        {
            temporary!(__tmp_13: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_13 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_11(
                    field_ptr!(this, __base),
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind(__tmp_13.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_19(
        this: Ptr<Self>,
        a_0: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        a_1: LvalueRef<CxxAllocator<i8>>,
    ) {
        let a_0 = a_0.as_pointer();
        let a_1 = a_1.as_pointer();
        {
            basic_string_construct_11(
                field_ptr!(this, __base),
                LvalueRef::bind((a_0).clone()),
                LvalueRef::bind((a_1).clone()),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_20(
        this: Ptr<Self>,
        a_0: Ptr<i8>,
        a_1: RvalueRef<i32>,
        a_2: RvalueRef<i32>,
    ) {
        let a_1 = a_1.as_pointer();
        let a_2 = a_2.as_pointer();
        {
            temporary!(__tmp_14: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_14 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_12(
                    field_ptr!(this, __base),
                    (a_0).clone(),
                    (a_1.read()) as usize,
                    (a_2.read()) as usize,
                    LvalueRef::bind(__tmp_14.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl Name {
    pub fn constructor_1_21(
        this: Ptr<Self>,
        a_0: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        a_1: RvalueRef<i32>,
        a_2: RvalueRef<i32>,
        a_3: LvalueRef<CxxAllocator<i8>>,
    ) {
        let a_0 = a_0.as_pointer();
        let a_1 = a_1.as_pointer();
        let a_2 = a_2.as_pointer();
        let a_3 = a_3.as_pointer();
        {
            basic_string_construct_13(
                field_ptr!(this, __base),
                LvalueRef::bind((a_0).clone()),
                (a_1.read()) as usize,
                (a_2.read()) as usize,
                LvalueRef::bind((a_3).clone()),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Name {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: Vec<i8>,
}
impl Name {
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Name>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base)
            .write(field!(_a0, __base).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
pub fn show_14() {
    let s: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_s = DestroyGuard::new(&s);
    object!(n, Name::construct_1());
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_15(a: LvalueRef<CxxAllocator<i8>>) {
    let a = a.as_pointer();
    let s: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_s = DestroyGuard::new(&s);
    object!(n, Name::constructor_1_2(LvalueRef::bind((a).clone())));
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_16(a: LvalueRef<Const<Vec<i8>>>) {
    let a = a.const_cast();
    let s: Value<Vec<i8>> = Rc::new(RefCell::new((*a.upgrade().deref()).clone()));
    let _dtor_s = DestroyGuard::new(&s);
    object!(n, Name::constructor_1_3(LvalueRef::bind((a).clone())));
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_17(a_0: LvalueRef<Const<Vec<i8>>>, a_1: RvalueRef<i32>) {
    let a_0 = a_0.const_cast();
    let a_1 = a_1.as_pointer();
    object!(s, Vec<i8>, |s| {
        temporary!(__tmp_15: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_15 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_5(
                s.clone(),
                LvalueRef::bind((a_0).clone()),
                (a_1.read()) as usize,
                LvalueRef::bind(__tmp_15.as_pointer()),
            )
        }
    });
    object!(
        n,
        Name::constructor_1_4(
            LvalueRef::bind((a_0).clone()),
            RvalueRef::bind((a_1).clone())
        )
    );
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_18(
    a_0: LvalueRef<Const<Vec<i8>>>,
    a_1: RvalueRef<i32>,
    a_2: LvalueRef<CxxAllocator<i8>>,
) {
    let a_0 = a_0.const_cast();
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    object!(s, Vec<i8>, |s| ({
        basic_string_construct_5(
            s.clone(),
            LvalueRef::bind((a_0).clone()),
            (a_1.read()) as usize,
            LvalueRef::bind((a_2).clone()),
        )
    }));
    object!(
        n,
        Name::constructor_1_5(
            LvalueRef::bind((a_0).clone()),
            RvalueRef::bind((a_1).clone()),
            LvalueRef::bind((a_2).clone())
        )
    );
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_19(a_0: LvalueRef<Const<Vec<i8>>>, a_1: RvalueRef<i32>, a_2: RvalueRef<i32>) {
    let a_0 = a_0.const_cast();
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    object!(s, Vec<i8>, |s| ({
        basic_string_construct_6(
            s.clone(),
            LvalueRef::bind((a_0).clone()),
            (a_1.read()) as usize,
            (a_2.read()) as usize,
        )
    }));
    object!(
        n,
        Name::constructor_1_6(
            LvalueRef::bind((a_0).clone()),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone())
        )
    );
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_20(
    a_0: LvalueRef<Const<Vec<i8>>>,
    a_1: RvalueRef<i32>,
    a_2: RvalueRef<i32>,
    a_3: LvalueRef<CxxAllocator<i8>>,
) {
    let a_0 = a_0.const_cast();
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_3 = a_3.as_pointer();
    object!(s, Vec<i8>, |s| ({
        basic_string_construct_7(
            s.clone(),
            LvalueRef::bind((a_0).clone()),
            (a_1.read()) as usize,
            (a_2.read()) as usize,
            LvalueRef::bind((a_3).clone()),
        )
    }));
    object!(
        n,
        Name::constructor_1_7(
            LvalueRef::bind((a_0).clone()),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            LvalueRef::bind((a_3).clone())
        )
    );
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_21(a_0: Ptr<i8>, a_1: RvalueRef<i32>) {
    let a_1 = a_1.as_pointer();
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __tmp_16 = { (a_1.read()) as usize };
        let mut __v = Vec::with_capacity((__tmp_16) + 1);
        (a_0).with_slice(__tmp_16, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    }));
    let _dtor_s = DestroyGuard::new(&s);
    object!(
        n,
        Name::constructor_1_8((a_0).clone(), RvalueRef::bind((a_1).clone()))
    );
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_22(a_0: Ptr<i8>, a_1: RvalueRef<i32>, a_2: LvalueRef<CxxAllocator<i8>>) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __tmp_17 = { (a_1.read()) as usize };
        let mut __v = Vec::with_capacity((__tmp_17) + 1);
        (a_0).with_slice(__tmp_17, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    }));
    let _dtor_s = DestroyGuard::new(&s);
    object!(
        n,
        Name::constructor_1_9(
            (a_0).clone(),
            RvalueRef::bind((a_1).clone()),
            LvalueRef::bind((a_2).clone())
        )
    );
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_23(a_0: Ptr<i8>, a_1: LvalueRef<CxxAllocator<i8>>) {
    let a_1 = a_1.as_pointer();
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (a_0).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    object!(
        n,
        Name::constructor_1_10((a_0).clone(), LvalueRef::bind((a_1).clone()))
    );
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_24(a_0: RvalueRef<i32>, a_1: RvalueRef<i8>) {
    let a_0 = a_0.as_pointer();
    let a_1 = a_1.as_pointer();
    object!(s, Vec<i8>, |s| {
        temporary!(__tmp_18: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_18 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            throwing_basic_string_construct_8(
                s.clone(),
                (a_0.read()) as usize,
                a_1.read(),
                LvalueRef::bind(__tmp_18.as_pointer()),
            )
        }
    });
    object!(
        n,
        Name::constructor_1_11(
            RvalueRef::bind((a_0).clone()),
            RvalueRef::bind((a_1).clone())
        )
    );
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_25(a_0: RvalueRef<i32>, a_1: RvalueRef<i8>, a_2: LvalueRef<CxxAllocator<i8>>) {
    let a_0 = a_0.as_pointer();
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    object!(s, Vec<i8>, |s| ({
        throwing_basic_string_construct_8(
            s.clone(),
            (a_0.read()) as usize,
            a_1.read(),
            LvalueRef::bind((a_2).clone()),
        )
    }));
    object!(
        n,
        Name::constructor_1_12(
            RvalueRef::bind((a_0).clone()),
            RvalueRef::bind((a_1).clone()),
            LvalueRef::bind((a_2).clone())
        )
    );
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_26(a_0: RvalueRef<RandomAccessIterator<i8>>, a_1: RvalueRef<RandomAccessIterator<i8>>) {
    let a_0 = a_0.as_pointer();
    let a_1 = a_1.as_pointer();
    object!(s, Vec<i8>, |s| {
        temporary!(__tmp_19: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_19,
                Constructor::construct(__tmp_19.as_pointer(), (((a_0).clone()).bind_rvalue(),))
            );
            temporary!(
                __tmp_20,
                Constructor::construct(__tmp_20.as_pointer(), (((a_1).clone()).bind_rvalue(),))
            );
            temporary!(__tmp_21 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_9(
                s.clone(),
                ParameterObject::bind(__tmp_19.as_pointer()),
                ParameterObject::bind(__tmp_20.as_pointer()),
                LvalueRef::bind(__tmp_21.as_pointer()),
            )
        }
    });
    object!(
        n,
        Name::constructor_1_13(
            RvalueRef::bind((a_0).clone()),
            RvalueRef::bind((a_1).clone())
        )
    );
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_27(
    a_0: RvalueRef<RandomAccessIterator<i8>>,
    a_1: RvalueRef<RandomAccessIterator<i8>>,
    a_2: LvalueRef<CxxAllocator<i8>>,
) {
    let a_0 = a_0.as_pointer();
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    object!(s, Vec<i8>, |s| {
        temporary!(__tmp_22: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_22,
                Constructor::construct(__tmp_22.as_pointer(), (((a_0).clone()).bind_rvalue(),))
            );
            temporary!(
                __tmp_23,
                Constructor::construct(__tmp_23.as_pointer(), (((a_1).clone()).bind_rvalue(),))
            );
            basic_string_construct_9(
                s.clone(),
                ParameterObject::bind(__tmp_22.as_pointer()),
                ParameterObject::bind(__tmp_23.as_pointer()),
                LvalueRef::bind((a_2).clone()),
            )
        }
    });
    object!(
        n,
        Name::constructor_1_14(
            RvalueRef::bind((a_0).clone()),
            RvalueRef::bind((a_1).clone()),
            LvalueRef::bind((a_2).clone())
        )
    );
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_28(a: RvalueRef<CxxInitializerList<i8>>) {
    let a = a.as_pointer();
    object!(s, Vec<i8>, |s| {
        temporary!(__tmp_24: Value<CxxInitializerList<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_24 = Rc::new(RefCell::new((*a.upgrade().deref()).clone())));
            temporary!(__tmp_25 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_10(
                s.clone(),
                ParameterObject::bind(__tmp_24.as_pointer()),
                LvalueRef::bind(__tmp_25.as_pointer()),
            )
        }
    });
    object!(n, Name::constructor_1_15(RvalueRef::bind((a).clone())));
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_29(a_0: RvalueRef<CxxInitializerList<i8>>, a_1: LvalueRef<CxxAllocator<i8>>) {
    let a_0 = a_0.as_pointer();
    let a_1 = a_1.as_pointer();
    object!(s, Vec<i8>, |s| {
        temporary!(__tmp_26: Value<CxxInitializerList<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_26 = Rc::new(RefCell::new((*a_0.upgrade().deref()).clone())));
            basic_string_construct_10(
                s.clone(),
                ParameterObject::bind(__tmp_26.as_pointer()),
                LvalueRef::bind((a_1).clone()),
            )
        }
    });
    object!(
        n,
        Name::constructor_1_16(
            RvalueRef::bind((a_0).clone()),
            LvalueRef::bind((a_1).clone())
        )
    );
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_30(a_0: LvalueRef<Const<Vec<i8>>>, a_1: LvalueRef<CxxAllocator<i8>>) {
    let a_0 = a_0.const_cast();
    let a_1 = a_1.as_pointer();
    let s: Value<Vec<i8>> = Rc::new(RefCell::new((*a_0.upgrade().deref()).clone()));
    let _dtor_s = DestroyGuard::new(&s);
    object!(
        n,
        Name::constructor_1_17(
            LvalueRef::bind((a_0).clone()),
            LvalueRef::bind((a_1).clone())
        )
    );
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_31(a: RvalueRef<std_basic_string_view_char__std_char_traits_char__>) {
    let a = a.as_pointer();
    object!(s, Vec<i8>, |s| {
        temporary!(__tmp_27: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_27 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_11(
                s.clone(),
                LvalueRef::bind((a).clone()),
                LvalueRef::bind(__tmp_27.as_pointer()),
            )
        }
    });
    object!(n, Name::constructor_1_18(RvalueRef::bind((a).clone())));
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_32(
    a_0: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    a_1: LvalueRef<CxxAllocator<i8>>,
) {
    let a_0 = a_0.as_pointer();
    let a_1 = a_1.as_pointer();
    object!(s, Vec<i8>, |s| ({
        basic_string_construct_11(
            s.clone(),
            LvalueRef::bind((a_0).clone()),
            LvalueRef::bind((a_1).clone()),
        )
    }));
    object!(
        n,
        Name::constructor_1_19(
            RvalueRef::bind((a_0).clone()),
            LvalueRef::bind((a_1).clone())
        )
    );
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_33(a_0: Ptr<i8>, a_1: RvalueRef<i32>, a_2: RvalueRef<i32>) {
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    object!(s, Vec<i8>, |s| {
        temporary!(__tmp_28: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_28 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_12(
                s.clone(),
                (a_0).clone(),
                (a_1.read()) as usize,
                (a_2.read()) as usize,
                LvalueRef::bind(__tmp_28.as_pointer()),
            )
        }
    });
    object!(
        n,
        Name::constructor_1_20(
            (a_0).clone(),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone())
        )
    );
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn show_34(
    a_0: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    a_1: RvalueRef<i32>,
    a_2: RvalueRef<i32>,
    a_3: LvalueRef<CxxAllocator<i8>>,
) {
    let a_0 = a_0.as_pointer();
    let a_1 = a_1.as_pointer();
    let a_2 = a_2.as_pointer();
    let a_3 = a_3.as_pointer();
    object!(s, Vec<i8>, |s| ({
        basic_string_construct_13(
            s.clone(),
            LvalueRef::bind((a_0).clone()),
            (a_1.read()) as usize,
            (a_2.read()) as usize,
            LvalueRef::bind((a_3).clone()),
        )
    }));
    object!(
        n,
        Name::constructor_1_21(
            RvalueRef::bind((a_0).clone()),
            RvalueRef::bind((a_1).clone()),
            RvalueRef::bind((a_2).clone()),
            LvalueRef::bind((a_3).clone())
        )
    );
    printf!(
        b"%s|%s\n",
        s.decay(),
        field_ref!(n.as_pointer(), __base).decay()
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let alloc: Value<CxxAllocator<i8>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
    let _dtor_alloc = DestroyGuard::new(&alloc);
    let l: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"lvalue")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_l = DestroyGuard::new(&l);
    {
        show_14()
    };
    {
        show_15(LvalueRef::bind(alloc.as_pointer()))
    };
    {
        show_16(LvalueRef::bind(l.as_pointer()))
    };
    {
        temporary!(__tmp_29: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_29 = Rc::new(RefCell::new(2)));
            show_17(
                LvalueRef::bind(l.as_pointer()),
                RvalueRef::bind(__tmp_29.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_30: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_30 = Rc::new(RefCell::new(2)));
            show_18(
                LvalueRef::bind(l.as_pointer()),
                RvalueRef::bind(__tmp_30.as_pointer()),
                LvalueRef::bind(alloc.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_31: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_31 = Rc::new(RefCell::new(2)));
            temporary!(__tmp_32 = Rc::new(RefCell::new(3)));
            show_19(
                LvalueRef::bind(l.as_pointer()),
                RvalueRef::bind(__tmp_31.as_pointer()),
                RvalueRef::bind(__tmp_32.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_33: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_33 = Rc::new(RefCell::new(2)));
            temporary!(__tmp_34 = Rc::new(RefCell::new(3)));
            show_20(
                LvalueRef::bind(l.as_pointer()),
                RvalueRef::bind(__tmp_33.as_pointer()),
                RvalueRef::bind(__tmp_34.as_pointer()),
                LvalueRef::bind(alloc.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_35: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_35 = Rc::new(RefCell::new(4)));
            show_21(
                Ptr::<i8>::from_string_literal(b"C string"),
                RvalueRef::bind(__tmp_35.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_36: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_36 = Rc::new(RefCell::new(4)));
            show_22(
                Ptr::<i8>::from_string_literal(b"C string"),
                RvalueRef::bind(__tmp_36.as_pointer()),
                LvalueRef::bind(alloc.as_pointer()),
            )
        }
    };
    {
        show_23(
            Ptr::<i8>::from_string_literal(b"C string"),
            LvalueRef::bind(alloc.as_pointer()),
        )
    };
    {
        temporary!(__tmp_37: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_37 = Rc::new(RefCell::new(5)));
            temporary!(__tmp_38 = Rc::new(RefCell::new('x' as i8)));
            show_24(
                RvalueRef::bind(__tmp_37.as_pointer()),
                RvalueRef::bind(__tmp_38.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_39: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_39 = Rc::new(RefCell::new(5)));
            temporary!(__tmp_40 = Rc::new(RefCell::new('x' as i8)));
            show_25(
                RvalueRef::bind(__tmp_39.as_pointer()),
                RvalueRef::bind(__tmp_40.as_pointer()),
                LvalueRef::bind(alloc.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_41: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_41 = Rc::new(RefCell::new(RandomAccessIterator::Vec(l.decay()))));
            temporary!(
                __tmp_42 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                    (l.decay()).to_last()
                )))
            );
            show_26(
                RvalueRef::bind(__tmp_41.as_pointer()),
                RvalueRef::bind(__tmp_42.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_43: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_43 = Rc::new(RefCell::new(RandomAccessIterator::Vec(l.decay()))));
            temporary!(
                __tmp_44 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                    (l.decay()).to_last()
                )))
            );
            show_27(
                RvalueRef::bind(__tmp_43.as_pointer()),
                RvalueRef::bind(__tmp_44.as_pointer()),
                LvalueRef::bind(alloc.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_46: Value<Box<[ i8 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_45: Value<CxxInitializerList<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_45 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(
                        __tmp_46 = Rc::new(RefCell::new(Box::<[_]>::from(['a' as i8, 'b' as i8,])))
                    )
                    .decay(),
                    2
                )))
            );
            show_28(RvalueRef::bind(__tmp_45.as_pointer()))
        }
    };
    {
        temporary!(__tmp_48: Value<Box<[ i8 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_47: Value<CxxInitializerList<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_47 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(
                        __tmp_48 = Rc::new(RefCell::new(Box::<[_]>::from(['a' as i8, 'b' as i8,])))
                    )
                    .decay(),
                    2
                )))
            );
            show_29(
                RvalueRef::bind(__tmp_47.as_pointer()),
                LvalueRef::bind(alloc.as_pointer()),
            )
        }
    };
    {
        show_30(
            LvalueRef::bind(l.as_pointer()),
            LvalueRef::bind(alloc.as_pointer()),
        )
    };
    {
        temporary!(__tmp_49: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_49,
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __tmp_49.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"view")
                )
            );
            show_31(RvalueRef::bind(__tmp_49.as_pointer()))
        }
    };
    {
        temporary!(__tmp_50: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_50,
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __tmp_50.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"view")
                )
            );
            show_32(
                RvalueRef::bind(__tmp_50.as_pointer()),
                LvalueRef::bind(alloc.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_51: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_51 = Rc::new(RefCell::new(3)));
            temporary!(__tmp_52 = Rc::new(RefCell::new(6)));
            show_33(
                Ptr::<i8>::from_string_literal(b"substring"),
                RvalueRef::bind(__tmp_51.as_pointer()),
                RvalueRef::bind(__tmp_52.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_53: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_54: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_53,
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    __tmp_53.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"substring")
                )
            );
            temporary!(__tmp_54 = Rc::new(RefCell::new(3)));
            temporary!(__tmp_55 = Rc::new(RefCell::new(6)));
            show_34(
                RvalueRef::bind(__tmp_53.as_pointer()),
                RvalueRef::bind(__tmp_54.as_pointer()),
                RvalueRef::bind(__tmp_55.as_pointer()),
                LvalueRef::bind(alloc.as_pointer()),
            )
        }
    };
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || {
        object!(s, Vec<i8>, |s| {
            temporary!(__tmp_56: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_56 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_35(
                    s.clone(),
                    Ptr::<i8>::from_string_literal(b"abc"),
                    5_usize,
                    1_usize,
                    LvalueRef::bind(__tmp_56.as_pointer()),
                )
            }
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"range")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let r: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_r = DestroyGuard::new(&r);
    {
        throwing_basic_string_reserve_36(LvalueRef::bind(r.as_pointer()), 100_usize)
    };
    printf!(
        b"%d\n",
        ((*r.borrow()).capacity().max(16) - 1 >= 100_usize) as i32
    );
    {
        let __s = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
        (*r.borrow_mut()).replace_chars(0, usize::MAX, &__s);
    };
    (*r.borrow_mut()).shrink_to_fit();
    printf!(
        b"%d\n",
        ((*r.borrow()).capacity().max(16) - 1 < 100_usize) as i32
    );
    0
}
pub fn throwing___throw_length_error_37(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_length_error as ZeroInitialization>::zero_init());
            std_length_error::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::length_error",
        [
            ("St12length_error", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn throwing___throw_out_of_range_2(mut what: Ptr<i8>) {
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
pub fn throwing___throw_bad_alloc_38() {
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
pub fn basic_string_construct_5(
    __return: Ptr<Vec<i8>>,
    other: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let other = other.const_cast();
    let _a2 = _a2.const_cast();
    if ({ pos } > { (*other.upgrade().deref()).len() - 1 }) {
        {
            throwing___throw_out_of_range_2(Ptr::<i8>::from_string_literal(
                b"basic_string::basic_string",
            ))
        };
    }
    __return.write({
        let mut __tmp_57 = { (other.decay()).offset((pos) as isize) };
        let mut __tmp_58 =
            { (((*other.upgrade().deref()).len() - 1) as u64).wrapping_sub(pos as u64) as usize };
        let mut __v = Vec::with_capacity((__tmp_58) + 1);
        (__tmp_57).with_slice(__tmp_58, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_construct_6(
    __return: Ptr<Vec<i8>>,
    other: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    mut n: usize,
) {
    let other = other.const_cast();
    if ({ pos } > { (*other.upgrade().deref()).len() - 1 }) {
        {
            throwing___throw_out_of_range_2(Ptr::<i8>::from_string_literal(
                b"basic_string::basic_string",
            ))
        };
    }
    __return.write({
        let mut __tmp_59 = { (other.decay()).offset((pos) as isize) };
        let mut __tmp_60 = {
            (libcc2rs::min(n as u64, {
                (((*other.upgrade().deref()).len() - 1) as u64).wrapping_sub(pos as u64)
            })) as usize
        };
        let mut __v = Vec::with_capacity((__tmp_60) + 1);
        (__tmp_59).with_slice(__tmp_60, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_construct_12(
    __return: Ptr<Vec<i8>>,
    view: Ptr<i8>,
    mut pos: usize,
    mut n: usize,
    _a3: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let _a3 = _a3.const_cast();
    object!(
        chars,
        std_basic_string_view_char__std_char_traits_char__::constructor_4((view).clone())
    );
    if pos
        > ({
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                chars.as_pointer(),
            ))
        })
    {
        {
            throwing___throw_out_of_range_2(Ptr::<i8>::from_string_literal(
                b"basic_string::basic_string",
            ))
        };
    }
    __return.write({
        let mut __tmp_61 = {
            ({
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    chars.as_pointer(),
                ))
            })
            .offset((pos) as isize)
        };
        let mut __tmp_62 = {
            (libcc2rs::min(
                n as u64,
                (({
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        chars.as_pointer(),
                    ))
                }) as u64)
                    .wrapping_sub(pos as u64),
            )) as usize
        };
        let mut __v = Vec::with_capacity((__tmp_62) + 1);
        (__tmp_61).with_slice(__tmp_62, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_construct_35(
    __return: Ptr<Vec<i8>>,
    view: Ptr<i8>,
    mut pos: usize,
    mut n: usize,
    _a3: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let _a3 = _a3.const_cast();
    object!(
        chars,
        std_basic_string_view_char__std_char_traits_char__::constructor_4((view).clone())
    );
    if pos
        > ({
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                chars.as_pointer(),
            ))
        })
    {
        {
            throwing___throw_out_of_range_2(Ptr::<i8>::from_string_literal(
                b"basic_string::basic_string",
            ))
        };
    }
    __return.write({
        let mut __tmp_63 = {
            ({
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    chars.as_pointer(),
                ))
            })
            .offset((pos) as isize)
        };
        let mut __tmp_64 = {
            (libcc2rs::min(
                n as u64,
                (({
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        chars.as_pointer(),
                    ))
                }) as u64)
                    .wrapping_sub(pos as u64),
            )) as usize
        };
        let mut __v = Vec::with_capacity((__tmp_64) + 1);
        (__tmp_63).with_slice(__tmp_64, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_construct_9(
    __return: Ptr<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2 = _a2.const_cast();
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                let mut __tmp_65 = {
                    (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .const_cast()
                        .read()
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_65);
                    (*__b0).push(0)
                })
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_construct_10(
    __return: Ptr<Vec<i8>>,
    list: ParameterObject<CxxInitializerList<i8>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let list = list.as_pointer();
    let _a1 = _a1.const_cast();
    __return.write({
        let mut __tmp_66 = { { (*list.upgrade().deref()).begin() } };
        let mut __tmp_67 = { (*list.upgrade().deref()).size() };
        let mut __v = Vec::with_capacity((__tmp_67) + 1);
        (__tmp_66).with_slice(__tmp_67, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_construct_7(
    __return: Ptr<Vec<i8>>,
    other: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    mut n: usize,
    _a3: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let other = other.const_cast();
    let _a3 = _a3.const_cast();
    {
        basic_string_construct_6(__return.clone(), LvalueRef::bind((other).clone()), pos, n)
    };
    return;
}
pub fn basic_string_max_size_39(_a0: LvalueRef<Const<Vec<i8>>>) -> usize {
    let _a0 = _a0.const_cast();
    return ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i8>() as u64) as u64)
        .wrapping_sub(1_u64) as usize;
}
pub fn basic_string_construct_11(
    __return: Ptr<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let view = view.const_cast();
    let _a1 = _a1.const_cast();
    __return.write({
        let mut __tmp_68 = {
            {
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __tmp_69 = {
            {
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __v = Vec::with_capacity((__tmp_69) + 1);
        (__tmp_68).with_slice(__tmp_69, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_construct_13(
    __return: Ptr<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    mut pos: usize,
    mut n: usize,
    _a3: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let view = view.const_cast();
    let _a3 = _a3.const_cast();
    {
        temporary!(__tmp_70: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_70 = Rc::new(RefCell::new({
                    std_basic_string_view_char__std_char_traits_char__::substr(
                        LvalueRef::bind((view).clone()),
                        pos,
                        n,
                    )
                }))
            );
            temporary!(__tmp_71 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_11(
                __return.clone(),
                LvalueRef::bind(__tmp_70.as_pointer()),
                LvalueRef::bind(__tmp_71.as_pointer()),
            )
        }
    };
    return;
}
pub fn char_traits_eq_3(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn check_memory_of_string_40(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i8>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_38()
        };
    }
}
pub fn throwing_basic_string_construct_8(
    __return: Ptr<Vec<i8>>,
    mut n: usize,
    mut c: i8,
    allocator: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let allocator = allocator.const_cast();
    if n >= ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i8>() as u64)
        as usize)
    {
        {
            throwing___throw_length_error_37(Ptr::<i8>::from_string_literal(
                b"basic_string::_M_create",
            ))
        };
    }
    ({ check_memory_of_string_40(n) });
    __return.write(
        vec![c; (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
pub fn throwing_basic_string_reserve_36(self_: LvalueRef<Vec<i8>>, mut n: usize) {
    let self_ = self_.as_pointer();
    if ({ n } > { ({ basic_string_max_size_39(LvalueRef::bind((self_).clone())) }) as usize }) {
        {
            throwing___throw_length_error_37(Ptr::<i8>::from_string_literal(
                b"basic_string::_M_create",
            ))
        };
    }
    ({ check_memory_of_string_40(n) });
    self_.with_mut(|__b0| (*__b0).reserve(((n) + 1).saturating_sub((*__b0).len())));
}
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
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
