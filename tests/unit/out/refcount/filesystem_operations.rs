extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_sentinel_t {}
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_array_new_length {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_bad_alloc,
}
impl std_bad_array_new_length {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_array_new_length>(c"St20bad_array_new_length"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_array_new_length::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                    .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                        std_bad_array_new_length,
                        __base
                    )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_array_new_length>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ))
    }
}
impl std_bad_array_new_length {
    fn delete_virtual(__p: Ptr<std_bad_array_new_length>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_array_new_length");
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_bad_alloc::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = _a0.const_cast();
        std_bad_alloc::constructor_2(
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
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = _a0.as_pointer();
        std_bad_alloc::constructor_3(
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
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_wchar_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_const_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char8_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u8>,
}
impl std_reverse_iterator_const_char8_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char8_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u8;
    type Pointer = Ptr<u8>;
    type Reference = LvalueRef<Const<u8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char16_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u16>,
}
impl std_reverse_iterator_const_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = Ptr<u16>;
    type Reference = LvalueRef<Const<u16>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char32_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u32>,
}
impl std_reverse_iterator_const_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = Ptr<u32>;
    type Reference = LvalueRef<Const<u32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_wchar_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_char16_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u16>,
}
impl std_reverse_iterator_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = Ptr<u16>;
    type Reference = LvalueRef<u16>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_char32_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u32>,
}
impl std_reverse_iterator_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = Ptr<u32>;
    type Reference = LvalueRef<u32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_char8_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u8>,
}
impl std_reverse_iterator_char8_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char8_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u8;
    type Pointer = Ptr<u8>;
    type Reference = LvalueRef<u8>;
    type IteratorCategory = RandomAccessIteratorTag;
}
thread_local!(
    pub static num_1: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_3: Value<i64> = Rc::new(RefCell::new((1000000000 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__1000000000_ {}
thread_local!(
    pub static num_5: Value<i64> =
        Rc::new(RefCell::new((1000000000_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_6: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1000000000__1_ {}
thread_local!(
    pub static num_7: Value<i64> = Rc::new(RefCell::new((60_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_8: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_60__1_ {}
thread_local!(
    pub static num_9: Value<i64> = Rc::new(RefCell::new((3600_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_10: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_3600__1_ {}
thread_local!(
    pub static num_11: Value<i64> = Rc::new(RefCell::new((86400_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_12: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_86400__1_ {}
thread_local!(
    pub static num_13: Value<i64> =
        Rc::new(RefCell::new((3600000000000_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_14: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_3600000000000__1_ {}
thread_local!(
    pub static num_15: Value<i64> =
        Rc::new(RefCell::new((60000000000_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_16: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_60000000000__1_ {}
thread_local!(
    pub static __is_ratio_v_17: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_18: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_19: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_20: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_21: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_22: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_23: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_24: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_25: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_26: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_27: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_28: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_29: Value<bool> = Rc::new(RefCell::new(true));
);
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_0: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(  { duration_cast_30 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_1: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(  { duration_cast_31 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn constructor_4_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_2: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(  { duration_cast_32 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_1__1000000000__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, count_).read();
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1000000000__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs = field!(other, count_).read();
            field!(this, count_).with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn zero() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_3: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_3 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::zero() }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn min() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_4: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_4 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::min() }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_5: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(  { duration_cast_33 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_6: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(  { duration_cast_34 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_4_5(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_7: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(  { duration_cast_35 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_1__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, count_).read();
    }
    pub fn operator_inc_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1__> {
        let this = this.as_pointer();
        field!(this, count_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn zero() -> std_chrono_duration_long__std_ratio_1__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_8: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_8 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::zero() }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn min() -> std_chrono_duration_long__std_ratio_1__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_9: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_9 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::min() }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn max() -> std_chrono_duration_long__std_ratio_1__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_10: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_10 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::max() }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_11: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_60__1__::count ( LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(  { duration_cast_36 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_60__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, count_).read();
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_3600__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, count_).read();
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i32>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub fn constructor_3_2(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub fn constructor_3_3(this: Ptr<Self>, count: LvalueRef<Const<u32>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_86400__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, count_).read();
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_86400__1__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs = field!(other, count_).read();
            field!(this, count_).with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn zero() -> std_chrono_duration_long__std_ratio_86400__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_12: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_86400__1__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_12 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::zero() }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub  fn constructor_2(this: Ptr<Self>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = d.const_cast(); field!(this, since_epoch_).write(d.read() ); } pub fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = this.const_cast(); return field!(this , since_epoch_).read() ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub  fn constructor_2(this: Ptr<Self>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = d.const_cast(); field!(this, since_epoch_).write(d.read() ); } pub fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = this.const_cast(); return field!(this , since_epoch_).read() ;
} pub fn min ( ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { let _noexcept = ::libcc2rs::NoExcept::new(); return { temporary!(__tmp_13: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __v: Value<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(  { std_chrono_duration_long__std_ratio_1__1000000000__::min ( ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_duration_values_long_ {}
impl std_chrono_duration_values_long_ {
    pub fn zero() -> i64 {
        return 0_i64;
    }
    pub fn max() -> i64 {
        return <i64>::MAX;
    }
    pub fn min() -> i64 {
        return -9223372036854775808 as i64;
    }
}
pub fn duration_cast_37(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_14: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_14 = Rc::new(RefCell::new(if (1000000000 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (1 as i64) as i64 })
                    } else {
                        if (1 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1000000000 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (1 as i64) as i64 })
                            } / { (1000000000 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_30(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_15: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_15 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    (d).clone(),
                                ))
                            }) as i64
                        } * { (1000000000 as i64) as i64 })
                    } else {
                        if (1000000000 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_1__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_1__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (1000000000 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_36(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_16: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_60__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_16 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_3600__1__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (60 as i64) as i64 })
                    } else {
                        if (60 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_3600__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_3600__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (60 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_33(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_17: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_17 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                    (d).clone(),
                                ))
                            }) as i64
                        } * { (60 as i64) as i64 })
                    } else {
                        if (60 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_60__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_60__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (60 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_34(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_18: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_18 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_86400__1__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (86400 as i64) as i64 })
                    } else {
                        if (86400 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_86400__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_86400__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (86400 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_35(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_19: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_19 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_3600__1__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (3600 as i64) as i64 })
                    } else {
                        if (3600 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_3600__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_3600__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (3600 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_31(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_20: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_20 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_3600__1__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (3600000000000 as i64) as i64 })
                    } else {
                        if (3600000000000 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_3600__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_3600__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (3600000000000 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_32(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_21: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_21 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                    (d).clone(),
                                ))
                            }) as i64
                        } * { (60000000000 as i64) as i64 })
                    } else {
                        if (60000000000 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_60__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_60__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (60000000000 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_3600__1__ {}
impl std_chrono_duration_long__std_ratio_3600__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
pub fn operator_add_38(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_23: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_22 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_23, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_23.as_pointer(), LvalueRef::bind((a ).clone() )) )) , )
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_24 = Rc::new(RefCell::new(b.read()))
                                    )),
                                )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_add_39(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_26: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_25 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_26 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_27, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_27.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_40(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_29: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_28 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_29 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_30, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_30.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_41(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_32: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_31 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_32 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_33, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_3(__tmp_33.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_42(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_35: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_34 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_35 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_36 = Rc::new(RefCell::new(b.read()))
                                    )),
                                )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_eq_43(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_37: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            {
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_37 = Rc::new(RefCell::new(a.read()))),
                ))
            }
        } == {
            {
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(
                        __tmp_38,
                        std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_3(
                            __tmp_38.as_pointer(),
                            LvalueRef::bind((b).clone())
                        )
                    ),
                ))
            }
        })
    };
}
pub fn operator_cmp_44(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_39: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(__tmp_39 = Rc::new(RefCell::new(a.read()))),
                ))
            }),
            &({
                std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                    temporary!(
                        __tmp_40,
                        std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_4(
                            __tmp_40.as_pointer(),
                            LvalueRef::bind((b).clone())
                        )
                    ),
                ))
            }),
        ))
    };
}pub fn operator_sub_45 ( t: LvalueRef<Const<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__ >>, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let t = t.const_cast();
    let d = d.const_cast();
    return {
        temporary!(__tmp_42: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_41 = Rc::new(RefCell::new(  { temporary!(__tmp_42 = Rc::new(RefCell::new(  { std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); operator_sub_41 ( LvalueRef ::bind ( __tmp_42.as_pointer() ) , LvalueRef ::bind ( (d ).clone() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_46(
    a: LvalueRef<Const<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_43: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_43 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_44 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_sub_42(
                LvalueRef::bind(__tmp_43.as_pointer()),
                LvalueRef::bind(__tmp_44.as_pointer()),
            )
        }
    };
}
pub fn __read_clock_47(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let time: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_45 = { time.as_pointer() };
        match nix::time::clock_gettime(nix::time::ClockId::from_raw(id)) {
            Ok(__ts) => {
                (__tmp_45).with_mut(|__t| {
                    __t.tv_sec = __ts.tv_sec() as i64;
                    __t.tv_nsec = __ts.tv_nsec() as i64;
                });
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    return {
        temporary!(__tmp_46: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_46 = Rc::new(RefCell::new(
                        (({ (*time.borrow()).tv_sec } as i64) * 1000000000_i64) + {
                            (*time.borrow()).tv_nsec
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
thread_local!(
    pub static is_steady_48: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_system_clock {}
impl std_chrono_system_clock {
    pub fn now ( ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_47: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_47 = Rc::new(RefCell::new(  { __read_clock_47 ( libc::CLOCK_REALTIME , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let t = t.const_cast();
        return {
            temporary!(__tmp_49: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_48: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_48 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_49 = Rc::new(RefCell::new({
                                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , )
                            }))
                        );
                        duration_cast_37(LvalueRef::bind(__tmp_49.as_pointer()))
                    }))
                )))
            }) as ::libc::time_t
        };
    }    pub fn from_time_t ( t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        let t: Value<::libc::time_t> = Rc::new(RefCell::new(t));
        return {
            temporary!(__tmp_51: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_50: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_50, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_50.as_pointer(), LvalueRef::bind(temporary!(__tmp_51, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_51.as_pointer(), LvalueRef::bind((t .as_pointer() ).reinterpret_cast::<i64 >() )) ) )) ) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
thread_local!(
    pub static is_steady_49: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_filesystem___file_clock {}
impl std_filesystem___file_clock {
    pub fn now ( ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_52: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_52 = Rc::new(RefCell::new({ std_chrono_system_clock::now() })));
                std_filesystem___file_clock::from_sys_2_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef ::bind ( __tmp_52.as_pointer() ) , )
            }
        };
    }    pub fn from_sys_2_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        let t = t.const_cast();
        return {
            temporary!(__tmp_54: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_56: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_55: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_53: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_53 = Rc::new(RefCell::new(  { temporary!(__tmp_54 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); temporary!(__tmp_55, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_55.as_pointer(), LvalueRef::bind(temporary!(__tmp_56 = Rc::new(RefCell::new(6437664000_i64 ))) )) ); operator_sub_40 ( LvalueRef ::bind ( __tmp_54.as_pointer() ) , LvalueRef ::bind ( __tmp_55.as_pointer() ) , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
pub type std_errc = i32;
pub const std_errc_address_family_not_supported: std_errc = 97;
pub const std_errc_address_in_use: std_errc = 98;
pub const std_errc_address_not_available: std_errc = 99;
pub const std_errc_already_connected: std_errc = 106;
pub const std_errc_argument_list_too_long: std_errc = 7;
pub const std_errc_argument_out_of_domain: std_errc = 33;
pub const std_errc_bad_address: std_errc = 14;
pub const std_errc_bad_file_descriptor: std_errc = 9;
pub const std_errc_bad_message: std_errc = 74;
pub const std_errc_broken_pipe: std_errc = 32;
pub const std_errc_connection_aborted: std_errc = 103;
pub const std_errc_connection_already_in_progress: std_errc = 114;
pub const std_errc_connection_refused: std_errc = 111;
pub const std_errc_connection_reset: std_errc = 104;
pub const std_errc_cross_device_link: std_errc = 18;
pub const std_errc_destination_address_required: std_errc = 89;
pub const std_errc_device_or_resource_busy: std_errc = 16;
pub const std_errc_directory_not_empty: std_errc = 39;
pub const std_errc_executable_format_error: std_errc = 8;
pub const std_errc_file_exists: std_errc = 17;
pub const std_errc_file_too_large: std_errc = 27;
pub const std_errc_filename_too_long: std_errc = 36;
pub const std_errc_function_not_supported: std_errc = 38;
pub const std_errc_host_unreachable: std_errc = 113;
pub const std_errc_identifier_removed: std_errc = 43;
pub const std_errc_illegal_byte_sequence: std_errc = 84;
pub const std_errc_inappropriate_io_control_operation: std_errc = 25;
pub const std_errc_interrupted: std_errc = 4;
pub const std_errc_invalid_argument: std_errc = 22;
pub const std_errc_invalid_seek: std_errc = 29;
pub const std_errc_io_error: std_errc = 5;
pub const std_errc_is_a_directory: std_errc = 21;
pub const std_errc_message_size: std_errc = 90;
pub const std_errc_network_down: std_errc = 100;
pub const std_errc_network_reset: std_errc = 102;
pub const std_errc_network_unreachable: std_errc = 101;
pub const std_errc_no_buffer_space: std_errc = 105;
pub const std_errc_no_child_process: std_errc = 10;
pub const std_errc_no_link: std_errc = 67;
pub const std_errc_no_lock_available: std_errc = 37;
pub const std_errc_no_message_available: std_errc = 61;
pub const std_errc_no_message: std_errc = 42;
pub const std_errc_no_protocol_option: std_errc = 92;
pub const std_errc_no_space_on_device: std_errc = 28;
pub const std_errc_no_stream_resources: std_errc = 63;
pub const std_errc_no_such_device_or_address: std_errc = 6;
pub const std_errc_no_such_device: std_errc = 19;
pub const std_errc_no_such_file_or_directory: std_errc = 2;
pub const std_errc_no_such_process: std_errc = 3;
pub const std_errc_not_a_directory: std_errc = 20;
pub const std_errc_not_a_socket: std_errc = 88;
pub const std_errc_not_a_stream: std_errc = 60;
pub const std_errc_not_connected: std_errc = 107;
pub const std_errc_not_enough_memory: std_errc = 12;
pub const std_errc_not_supported: std_errc = 95;
pub const std_errc_operation_canceled: std_errc = 125;
pub const std_errc_operation_in_progress: std_errc = 115;
pub const std_errc_operation_not_permitted: std_errc = 1;
pub const std_errc_operation_not_supported: std_errc = 95;
pub const std_errc_operation_would_block: std_errc = 11;
pub const std_errc_owner_dead: std_errc = 130;
pub const std_errc_permission_denied: std_errc = 13;
pub const std_errc_protocol_error: std_errc = 71;
pub const std_errc_protocol_not_supported: std_errc = 93;
pub const std_errc_read_only_file_system: std_errc = 30;
pub const std_errc_resource_deadlock_would_occur: std_errc = 35;
pub const std_errc_resource_unavailable_try_again: std_errc = 11;
pub const std_errc_result_out_of_range: std_errc = 34;
pub const std_errc_state_not_recoverable: std_errc = 131;
pub const std_errc_stream_timeout: std_errc = 62;
pub const std_errc_text_file_busy: std_errc = 26;
pub const std_errc_timed_out: std_errc = 110;
pub const std_errc_too_many_files_open_in_system: std_errc = 23;
pub const std_errc_too_many_files_open: std_errc = 24;
pub const std_errc_too_many_links: std_errc = 31;
pub const std_errc_too_many_symbolic_link_levels: std_errc = 40;
pub const std_errc_value_too_large: std_errc = 75;
pub const std_errc_wrong_protocol_type: std_errc = 91;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_5_1(this: Ptr<Self>, mut first: Ptr<i8>, mut last: Ptr<i8>) {
        field!(this, data_).write(if { (first).clone() } == { (last).clone() } {
            Ptr::<i8>::null()
        } else {
            (first).clone()
        });
        field!(this, size_).write((((last).clone() - (first).clone()) as i64) as usize);
    }
}
thread_local!(
    pub static npos_50: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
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
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut pos: usize) -> LvalueRef<Const<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize));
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
                throwing___throw_out_of_range_51(Ptr::<i8>::from_string_literal(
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
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size_).read()) && (i < other.size_) {
                'for_body: {
                    if {
                        char_traits_lt_52(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_52(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if field!(this, size_).read() < other.size_ {
            -1_i32
        } else {
            if field!(this, size_).read() > other.size_ {
                1
            } else {
                0
            }
        };
    }
    pub fn find_45(this: LvalueRef<Const<Self>>, c: i8, mut pos: usize) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        'loop_: while pos < field!(this, size_).read() {
            'for_body: {
                if {
                    char_traits_eq_53(
                        LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize)),
                        LvalueRef::bind(c.as_pointer()),
                    )
                } {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return 18446744073709551615 as usize;
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_57: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_57 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_53(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_57.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
impl Default for std_basic_string_view_char__std_char_traits_char__ {
    fn default() -> Self {
        {
            std_basic_string_view_char__std_char_traits_char__ {
                data_: Ptr::<i8>::null(),
                size_: 0_usize,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i32>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size_).read()) && (i < other.size_) {
                'for_body: {
                    if {
                        char_traits_lt_55(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_55(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if field!(this, size_).read() < other.size_ {
            -1_i32
        } else {
            if field!(this, size_).read() > other.size_ {
                1
            } else {
                0
            }
        };
    }
}
impl Default for std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    fn default() -> Self {
        {
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
                data_: Ptr::<i32>::null(),
                size_: 0_usize,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u16>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<u16>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<u16>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write({
            std_basic_string_view_char16_t__std_char_traits_char16_t__::__length((chars).clone())
        });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut pos: usize) -> LvalueRef<Const<u16>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize));
    }
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char16_t__std_char_traits_char16_t__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size_).read()) && (i < other.size_) {
                'for_body: {
                    if {
                        char_traits_lt_57(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_57(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if field!(this, size_).read() < other.size_ {
            -1_i32
        } else {
            if field!(this, size_).read() > other.size_ {
                1
            } else {
                0
            }
        };
    }
    fn __length(mut chars: Ptr<u16>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_58: Value<u16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_58 = Rc::new(RefCell::new(0_u16)));
                char_traits_eq_58(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_58.as_pointer()),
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
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u32>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<u32>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<u32>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write({
            std_basic_string_view_char32_t__std_char_traits_char32_t__::__length((chars).clone())
        });
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char32_t__std_char_traits_char32_t__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size_).read()) && (i < other.size_) {
                'for_body: {
                    if {
                        char_traits_lt_60(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_60(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if field!(this, size_).read() < other.size_ {
            -1_i32
        } else {
            if field!(this, size_).read() > other.size_ {
                1
            } else {
                0
            }
        };
    }
    fn __length(mut chars: Ptr<u32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_59: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_59 = Rc::new(RefCell::new(0_u32)));
                char_traits_eq_61(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_59.as_pointer()),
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
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char8_t__std_char_traits_char8_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char8_t__std_char_traits_char8_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<u8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<u8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<u8> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char8_t__std_char_traits_char8_t__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size_).read()) && (i < other.size_) {
                'for_body: {
                    if {
                        char_traits_lt_63(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_63(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if field!(this, size_).read() < other.size_ {
            -1_i32
        } else {
            if field!(this, size_).read() > other.size_ {
                1
            } else {
                0
            }
        };
    }
}
pub fn operator_eq_64(
    a: std_basic_string_view_char__std_char_traits_char__,
    b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let b: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(b));
    return (({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(a.as_pointer()))
    }) == ({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(b.as_pointer()))
    })) && (({
        std_basic_string_view_char__std_char_traits_char__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            { (*b.borrow()).clone() },
        )
    }) == 0);
}
pub fn operator_eq_65(
    a: std_basic_string_view_char__std_char_traits_char__,
    b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let b: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(b));
    return (({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(a.as_pointer()))
    }) == ({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(b.as_pointer()))
    })) && (({
        std_basic_string_view_char__std_char_traits_char__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            { (*b.borrow()).clone() },
        )
    }) == 0);
}
pub fn operator_cmp_66(
    a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let mut order: i32 = {
        std_basic_string_view_char__std_char_traits_char__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    };
    return if order < 0 {
        *libcc2rs::strong_ordering_less().upgrade().deref()
    } else {
        if order > 0 {
            *libcc2rs::strong_ordering_greater().upgrade().deref()
        } else {
            *libcc2rs::strong_ordering_equivalent().upgrade().deref()
        }
    };
}
pub fn operator_cmp_67(
    a: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut b: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
        Rc::new(RefCell::new(a));
    let mut order: i32 = {
        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    };
    return if order < 0 {
        *libcc2rs::strong_ordering_less().upgrade().deref()
    } else {
        if order > 0 {
            *libcc2rs::strong_ordering_greater().upgrade().deref()
        } else {
            *libcc2rs::strong_ordering_equivalent().upgrade().deref()
        }
    };
}
pub fn operator_cmp_68(
    a: std_basic_string_view_char8_t__std_char_traits_char8_t__,
    mut b: std_basic_string_view_char8_t__std_char_traits_char8_t__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_char8_t__std_char_traits_char8_t__> =
        Rc::new(RefCell::new(a));
    let mut order: i32 = {
        std_basic_string_view_char8_t__std_char_traits_char8_t__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    };
    return if order < 0 {
        *libcc2rs::strong_ordering_less().upgrade().deref()
    } else {
        if order > 0 {
            *libcc2rs::strong_ordering_greater().upgrade().deref()
        } else {
            *libcc2rs::strong_ordering_equivalent().upgrade().deref()
        }
    };
}
pub fn operator_cmp_69(
    a: std_basic_string_view_char16_t__std_char_traits_char16_t__,
    mut b: std_basic_string_view_char16_t__std_char_traits_char16_t__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_char16_t__std_char_traits_char16_t__> =
        Rc::new(RefCell::new(a));
    let mut order: i32 = {
        std_basic_string_view_char16_t__std_char_traits_char16_t__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    };
    return if order < 0 {
        *libcc2rs::strong_ordering_less().upgrade().deref()
    } else {
        if order > 0 {
            *libcc2rs::strong_ordering_greater().upgrade().deref()
        } else {
            *libcc2rs::strong_ordering_equivalent().upgrade().deref()
        }
    };
}
pub fn operator_cmp_70(
    a: std_basic_string_view_char32_t__std_char_traits_char32_t__,
    mut b: std_basic_string_view_char32_t__std_char_traits_char32_t__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_char32_t__std_char_traits_char32_t__> =
        Rc::new(RefCell::new(a));
    let mut order: i32 = {
        std_basic_string_view_char32_t__std_char_traits_char32_t__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    };
    return if order < 0 {
        *libcc2rs::strong_ordering_less().upgrade().deref()
    } else {
        if order > 0 {
            *libcc2rs::strong_ordering_greater().upgrade().deref()
        } else {
            *libcc2rs::strong_ordering_equivalent().upgrade().deref()
        }
    };
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_12_2(
        this: Ptr<Self>,
        mut first: Ptr<u32>,
        mut last: Ptr<u32>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char32_t_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_14_3(
        this: Ptr<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let chars = chars.const_cast();
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_63_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (chars ).clone() ) , )
        };
    }
}
thread_local!(
    pub static npos_71: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_cmp_72(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_cmp_67(
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind((a ).clone()) , )
            },
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind((b ).clone()) , )
            },
        )
    };
}
pub type anon_73 = usize;
pub const anon_73___local: anon_73 = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: i32,
    #[offset(28)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                n,
            )
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i32>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , )
                },
            )
        };
    }
    pub fn to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(
                __v.as_pointer(),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                },
                field!(this, size_).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_24(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn begin_25(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn end_26(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((field!(this, size_).read()) as isize);
    }
    pub fn end_27(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((field!(this, size_).read()) as isize);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_73___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_73___local as usize
        };
    }
    pub fn resize_41(this: LvalueRef<Self>, mut n: usize, mut c: i32) {
        let this = this.as_pointer();
        if n > field!(this, size_).read() {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60 ( LvalueRef::bind(this.clone()) , ( n ) . wrapping_sub ( field!(this , size_).read() ) , c , )
            };
        } else {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , n , )
            };
        }
    }
    pub fn resize_42(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_41(
                LvalueRef::bind(this.clone()),
                n,
                0_i32,
            )
        };
    }
    pub fn operator_index_49(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef ::bind ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) ) ;
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<i32> = {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            };
        } else {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , ) }   , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(
                        field!(this, data_).cloned(),
                        (field!(this, size_).read()).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if n != 0_usize {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this.clone()),
                1_usize,
                c,
            )
        };
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __length(mut chars: Ptr<i32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_60: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_60 = Rc::new(RefCell::new(0_i32)));
                char_traits_eq_74(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_60.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __copy(mut to: Ptr<i32>, mut from: Ptr<i32>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(to, i).write(elem!(from, i).read());
                }
                i.prefix_inc();
            }
        }
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_i32);
        }
    }
    fn __release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..({ checked_array_size_75((n).wrapping_add(1_usize)) }))
                    .map(|_| 0_i32)
                    .collect::<Box<[i32]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            {
                throwing___throw_length_error_76(Ptr::<i8>::from_string_literal(
                    b"basic_string::_M_create",
                ))
            };
        }
        return if (n < (2_usize).wrapping_mul({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this.clone()),
            )
        })) && (n > (anon_73___local as usize))
        {
            ( 2_usize ) . wrapping_mul (   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )
        } else {
            n
        };
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        };
        let mut grown: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i32> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    pub fn __resize_and_overwrite_43_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_bits_basic_string_h_4535_9_(
        this: LvalueRef<Self>,
        mut n: usize,
        f: FnPtr<fn(Ptr<i32>, i32) -> i32>,
    ) {
        let this = this.as_pointer();
        let f: Value<FnPtr<fn(Ptr<i32>, i32) -> i32>> = Rc::new(RefCell::new(f));
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_42(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this.clone()),
                {
                    ({
                        (*f.borrow()) .call (   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data ( LvalueRef::bind(this.clone()) , ) }   ,   n as i32   , )
                    }) as usize
                },
            )
        };
    }
    pub fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) ,   ( first .read() ) as i32   , )
                };
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) }   ).as_pointer() ) ;
    }
    pub fn append_61_const_char32_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<u32>,
        mut last: Ptr<u32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) ,   ( first .read() ) as i32   , )
                };
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) }   ).as_pointer() ) ;
    }
    pub fn append_63_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let chars = chars.const_cast();
        let view: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(chars.read()));
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(view .as_pointer() ) , ) }   ,   { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size ( LvalueRef::bind(view .as_pointer() ) , ) }   , ) }   ).as_pointer() ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
thread_local!(
    pub static npos_77: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_cmp_78(
    a: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_cmp_69(
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::to_std_basic_string_view_char16_t__std_char_traits_char16_t__ ( LvalueRef::bind((a ).clone()) , )
            },
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::to_std_basic_string_view_char16_t__std_char_traits_char16_t__ ( LvalueRef::bind((b ).clone()) , )
            },
        )
    };
}
pub type anon_79 = usize;
pub const anon_79___local: anon_79 = 7;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u16>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: u16,
    #[offset(26)]
    #[byte_size(1)]
    allocator_: CxxAllocator<u16>,
}
impl std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<u16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u16);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<u16>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<u16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u16);
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_u16);
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release ( LvalueRef::bind((other ).clone()) , )
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<u16>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , n , )
        };
    }
    pub fn to_std_basic_string_view_char16_t__std_char_traits_char16_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char16_t__std_char_traits_char16_t__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char16_t__std_char_traits_char16_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_3(
                __v.as_pointer(),
                {
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                },
                field!(this, size_).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_25(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn end_27(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( field!(this , size_).read() ) as isize ) ;
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u16>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_79___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_79___local as usize
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<u16>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<u16> = {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__grow ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            };
        } else {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__reallocate ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , ) }   , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(
                        field!(this, data_).cloned(),
                        (field!(this, size_).read()).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if n != 0_usize {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: u16) {
        let this = this.as_pointer();
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_60 ( LvalueRef::bind(this.clone()) , 1_usize , c , )
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __copy(mut to: Ptr<u16>, mut from: Ptr<u16>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(to, i).write(elem!(from, i).read());
                }
                i.prefix_inc();
            }
        }
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_u16);
        }
    }
    fn __release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, data_).write(Ptr::<u16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<u16> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..({ checked_array_size_80((n).wrapping_add(1_usize)) }))
                    .map(|_| 0_u16)
                    .collect::<Box<[u16]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<u16>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            {
                throwing___throw_length_error_76(Ptr::<i8>::from_string_literal(
                    b"basic_string::_M_create",
                ))
            };
        }
        return if (   n < ( 2_usize ) . wrapping_mul (   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )   ) && (   n > ( anon_79___local as usize )   ) { ( 2_usize ) . wrapping_mul (   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<u16> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        };
        let mut grown: Ptr<u16> = {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<u16> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<u16> = {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this.clone()) , n , )
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
}
impl Destructible
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_61_const_wchar_t_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
thread_local!(
    pub static npos_81: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_cmp_82(
    a: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_cmp_70(
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::to_std_basic_string_view_char32_t__std_char_traits_char32_t__ ( LvalueRef::bind((a ).clone()) , )
            },
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::to_std_basic_string_view_char32_t__std_char_traits_char32_t__ ( LvalueRef::bind((b ).clone()) , )
            },
        )
    };
}
pub type anon_83 = usize;
pub const anon_83___local: anon_83 = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u32>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: u32,
    #[offset(28)]
    #[byte_size(1)]
    allocator_: CxxAllocator<u32>,
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<u32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u32);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<u32>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<u32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u32);
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<u32>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , n , )
        };
    }
    pub fn to_std_basic_string_view_char32_t__std_char_traits_char32_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char32_t__std_char_traits_char32_t__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char32_t__std_char_traits_char32_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_3(
                __v.as_pointer(),
                {
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                },
                field!(this, size_).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_25(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn end_27(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( field!(this , size_).read() ) as isize ) ;
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_83___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_83___local as usize
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<u32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<u32> = {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__grow ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            };
        } else {
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (  { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__reallocate ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , ) }   , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(
                        field!(this, data_).cloned(),
                        (field!(this, size_).read()).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if n != 0_usize {
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: u32) {
        let this = this.as_pointer();
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_60 ( LvalueRef::bind(this.clone()) , 1_usize , c , )
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __copy(mut to: Ptr<u32>, mut from: Ptr<u32>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(to, i).write(elem!(from, i).read());
                }
                i.prefix_inc();
            }
        }
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_u32);
        }
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<u32> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..({ checked_array_size_84((n).wrapping_add(1_usize)) }))
                    .map(|_| 0_u32)
                    .collect::<Box<[u32]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<u32>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            {
                throwing___throw_length_error_76(Ptr::<i8>::from_string_literal(
                    b"basic_string::_M_create",
                ))
            };
        }
        return if (   n < ( 2_usize ) . wrapping_mul (   { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )   ) && (   n > ( anon_83___local as usize )   ) { ( 2_usize ) . wrapping_mul (   { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<u32> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        };
        let mut grown: Ptr<u32> = {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        };
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<u32> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<u32> = {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this.clone()) , n , )
        };
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    pub fn append_61_const_wchar_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_1());
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) ,   ( first .read() ) as u32   , )
                };
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (  { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) }   ).as_pointer() ) ;
    }
}
impl Destructible
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        first: ParameterObject<RandomAccessIterator<i8>>,
        last: ParameterObject<RandomAccessIterator<i8>>,
        allocator: LvalueRef<Const<CxxAllocator<u8>>>,
    ) {
        let first = first.as_pointer();
        let last = last.as_pointer();
        let allocator = allocator.const_cast();
        std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        {
            temporary!(__tmp_61: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_62: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_61,
                    Constructor::construct(
                        __tmp_61.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_62,
                    Constructor::construct(
                        __tmp_62.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::append_61_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char____void ( LvalueRef::bind(this.clone()) , ParameterObject::bind(__tmp_61.as_pointer()) , ParameterObject::bind(__tmp_62.as_pointer()) , )
            }
        };
    }
}
thread_local!(
    pub static npos_85: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_cmp_86(
    a: LvalueRef<
        Const<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_cmp_68(
            {
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::to_std_basic_string_view_char8_t__std_char_traits_char8_t__ ( LvalueRef::bind((a ).clone()) , )
            },
            {
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::to_std_basic_string_view_char8_t__std_char_traits_char8_t__ ( LvalueRef::bind((b ).clone()) , )
            },
        )
    };
}
pub type anon_87 = usize;
pub const anon_87___local: anon_87 = 15;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u8>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: u8,
    #[offset(25)]
    #[byte_size(1)]
    allocator_: CxxAllocator<u8>,
}
impl std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<u8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u8);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<u8>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<u8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u8);
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<u8>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u8>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        {
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                n,
            )
        };
    }
    pub fn to_std_basic_string_view_char8_t__std_char_traits_char8_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char8_t__std_char_traits_char8_t__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char8_t__std_char_traits_char8_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char8_t__std_char_traits_char8_t__::constructor_3(
                __v.as_pointer(),
                {
                    std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                },
                field!(this, size_).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_25(this: LvalueRef<Const<Self>>) -> Ptr<u8> {
        let this = this.const_cast();
        return {
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn end_27(this: LvalueRef<Const<Self>>) -> Ptr<u8> {
        let this = this.const_cast();
        return ({
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((field!(this, size_).read()) as isize);
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u8>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_87___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_87___local as usize
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<u8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<u8> = {
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
            {
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
            {
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            };
        } else {
            {
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (  { std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u8,
    ) -> LvalueRef<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__reallocate ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , ) }   , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(
                        field!(this, data_).cloned(),
                        (field!(this, size_).read()).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if n != 0_usize {
            {
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: u8) {
        let this = this.as_pointer();
        {
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::append_60(
                LvalueRef::bind(this.clone()),
                1_usize,
                c,
            )
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<u8> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __copy(mut to: Ptr<u8>, mut from: Ptr<u8>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(to, i).write(elem!(from, i).read());
                }
                i.prefix_inc();
            }
        }
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_u8);
        }
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<u8> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..({ checked_array_size_88((n).wrapping_add(1_usize)) }))
                    .map(|_| 0_u8)
                    .collect::<Box<[u8]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<u8>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            {
                throwing___throw_length_error_76(Ptr::<i8>::from_string_literal(
                    b"basic_string::_M_create",
                ))
            };
        }
        return if (n < (2_usize).wrapping_mul({
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::capacity(
                LvalueRef::bind(this.clone()),
            )
        })) && (n > (anon_87___local as usize))
        {
            ( 2_usize ) . wrapping_mul (   { std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )
        } else {
            n
        };
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<u8> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        };
        let mut grown: Ptr<u8> = {
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<u8> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<u8> = {
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        {
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    pub fn append_61_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char____void(
        this: LvalueRef<Self>,
        first: ParameterObject<RandomAccessIterator<i8>>,
        last: ParameterObject<RandomAccessIterator<i8>>,
    ) -> LvalueRef<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>
    {
        let first = first.as_pointer();
        let last = last.as_pointer();
        let this = this.as_pointer();
        object!(chars, std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::constructor_1());
        'loop_: while NotEqualComparable::is_not_equal(
            ((first).clone()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                {
                    std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) ,   (  (Indirection::indirection(((first ).clone()).bind_lvalue_const())).const_cast() .read()  ) as u8   , )
                };
            }
            PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
        }
        return LvalueRef ::bind ( (  { std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) }   ).as_pointer() ) ;
    }
}
impl Destructible for std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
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
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std_error_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_error_category_VTable>,
}
pub struct std_error_category_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_error_category>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_error_category>),
    pub __destroy: fn(Ptr<std_error_category>),
    pub name: fn(LvalueRef<Const<std_error_category>>) -> Ptr<i8>,
    pub message: fn(LvalueRef<Const<std_error_category>>, Ptr<Vec<i8>>, i32),
    pub default_error_condition:
        fn(LvalueRef<Const<std_error_category>>, i32) -> std_error_condition,
    pub equivalent_8: fn(
        LvalueRef<Const<std_error_category>>,
        i32,
        LvalueRef<Const<std_error_condition>>,
    ) -> bool,
    pub equivalent_9:
        fn(LvalueRef<Const<std_error_category>>, LvalueRef<Const<std_error_code>>, i32) -> bool,
}
impl std_error_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std_error_category>(c"St14error_category"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        name: |__this| pure_virtual_call(),
        message: |__this, __a0, __a1| pure_virtual_call(),
        default_error_condition: |__this, __a0| {
            std_error_category::default_error_condition(LvalueRef::bind(__this.const_cast()), __a0)
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std_error_category>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().name;
        __f(this)
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().message;
        __f(this, __a0, __a1)
    }
    pub fn default_error_condition_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
    ) -> std_error_condition {
        let __f = this
            .const_cast()
            .with(|__s| __s.__vptr)
            .get()
            .default_error_condition;
        __f(this, __a0)
    }
    pub fn equivalent_8_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
        __a1: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().equivalent_8;
        __f(this, __a0, __a1)
    }
    pub fn equivalent_9_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: LvalueRef<Const<std_error_code>>,
        __a1: i32,
    ) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().equivalent_9;
        __f(this, __a0, __a1)
    }
}
impl std_error_category {
    fn delete_virtual(__p: Ptr<std_error_category>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_error_category {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_error_category::__VTABLE_0));
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return this == (other);
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(this), &(other)));
    }
}
impl std_error_condition {
    pub fn constructor_3_1(this: Ptr<Self>, mut e: std_errc) {
        this.write({ make_error_condition_90(e) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_error_condition {
    #[offset(0)]
    value_: i32,
    #[offset(8)]
    #[byte_size(8)]
    category_: Ptr<std_error_category>,
}
impl std_error_condition {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_pointer();
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_error_condition::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ generic_category_91() }).const_cast()),
            )
        };
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, value_).read();
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, category_).cloned());
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_error_category::message_virtual(
                LvalueRef::bind(field!(this, category_).cloned()),
                __return.clone(),
                field!(this, value_).read(),
            )
        };
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, value_).read() != 0;
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        {
            std_error_condition {
                value_: 0,
                category_: (({ generic_category_91() }).const_cast()),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_error_code {
    #[offset(0)]
    value_: i32,
    #[offset(8)]
    #[byte_size(8)]
    category_: Ptr<std_error_category>,
}
impl std_error_code {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_pointer();
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_error_code::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ system_category_92() }).const_cast()),
            )
        };
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, value_).read();
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, category_).cloned());
    }
    pub fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.const_cast();
        return {
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(field!(this, category_).cloned()),
                field!(this, value_).read(),
            )
        };
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_error_category::message_virtual(
                LvalueRef::bind(field!(this, category_).cloned()),
                __return.clone(),
                field!(this, value_).read(),
            )
        };
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, value_).read() != 0;
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        {
            std_error_code {
                value_: 0,
                category_: (({ system_category_92() }).const_cast()),
            }
        }
    }
}
pub fn make_error_code_93(mut e: std_errc) -> std_error_code {
    return {
        let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_code::constructor_2(
            __v.as_pointer(),
            e as i32,
            LvalueRef::bind(({ generic_category_91() }).const_cast()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn make_error_condition_90(mut e: std_errc) -> std_error_condition {
    return {
        let __v: Value<std_error_condition> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_condition::constructor_2(
            __v.as_pointer(),
            e as i32,
            LvalueRef::bind(({ generic_category_91() }).const_cast()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_eq_94(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_error_category::operator_eq(
            LvalueRef::bind(
                ({ std_error_condition::category(LvalueRef::bind((a).clone())) }).const_cast(),
            ),
            LvalueRef::bind(
                ({ std_error_condition::category(LvalueRef::bind((b).clone())) }).const_cast(),
            ),
        )
    }) && ({ { std_error_condition::value(LvalueRef::bind((a).clone())) } } == {
        { std_error_condition::value(LvalueRef::bind((b).clone())) }
    });
}
pub fn operator_eq_95(
    a: LvalueRef<Const<std_error_code>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_error_category::equivalent_8_virtual(
            LvalueRef::bind(
                ({ std_error_code::category(LvalueRef::bind((a).clone())) }).const_cast(),
            ),
            { std_error_code::value(LvalueRef::bind((a).clone())) },
            LvalueRef::bind((b).clone()),
        )
    }) || ({
        std_error_category::equivalent_9_virtual(
            LvalueRef::bind(
                ({ std_error_condition::category(LvalueRef::bind((b).clone())) }).const_cast(),
            ),
            LvalueRef::bind((a).clone()),
            { std_error_condition::value(LvalueRef::bind((b).clone())) },
        )
    });
}
impl std_error_category {
    pub fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.const_cast();
        return {
            let __v: Value<std_error_condition> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_condition::constructor_2(
                __v.as_pointer(),
                code,
                LvalueRef::bind((this).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_error_category {
    pub fn equivalent_8(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
        condition: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let this = this.const_cast();
        let condition = condition.const_cast();
        return {
            temporary!(__tmp_63: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_63 = Rc::new(RefCell::new({
                        std_error_category::default_error_condition_virtual(
                            LvalueRef::bind(this.clone()),
                            code,
                        )
                    }))
                );
                operator_eq_94(
                    LvalueRef::bind(__tmp_63.as_pointer()),
                    LvalueRef::bind((condition).clone()),
                )
            }
        };
    }
}
impl std_error_category {
    pub fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = this.const_cast();
        let code = code.const_cast();
        return ({
            std_error_category::operator_eq(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind(
                    ({ std_error_code::category(LvalueRef::bind((code).clone())) }).const_cast(),
                ),
            )
        }) && ({ { std_error_code::value(LvalueRef::bind((code).clone())) } } == {
            condition
        });
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_generic_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_generic_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_generic_category>(c"St27__cpp2rust_generic_category"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_generic_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_generic_category>(
                    offset_of_field!(std___cpp2rust_generic_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_generic_category>(
                        offset_of_field!(std___cpp2rust_generic_category, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| {
            std_error_category::default_error_condition(LvalueRef::bind(__this.const_cast()), __a0)
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_generic_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_generic_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_generic_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"generic");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (libcc2rs::c_strerror(code)).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_generic_category::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_system_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_system_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_system_category>(c"St26__cpp2rust_system_category"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_system_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                    offset_of_field!(std___cpp2rust_system_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                        offset_of_field!(std___cpp2rust_system_category, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                        offset_of_field!(std___cpp2rust_system_category, __base),
                    ),
                ),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_system_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl std___cpp2rust_system_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_system_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"system");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (libcc2rs::c_strerror(code)).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.const_cast();
        let mut known: bool =
            (code >= 0) && (code <= libc::EHWPOISON) && (code != 41) && (code != 58);
        if known {
            return {
                let __v: Value<std_error_condition> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_error_condition::constructor_2(
                    __v.as_pointer(),
                    code,
                    LvalueRef::bind(({ generic_category_91() }).const_cast()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        return {
            let __v: Value<std_error_condition> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_condition::constructor_2(
                __v.as_pointer(),
                code,
                LvalueRef::bind(field_ptr!(this, __base)),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_system_category::__VTABLE_0));
    }
}
pub fn generic_category_91() -> LvalueRef<Const<std_error_category>> {
    let _ = category_96.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_96.with(|v| v.as_pointer()), __base));
}
pub fn system_category_92() -> LvalueRef<Const<std_error_category>> {
    let _ = category_97.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_97.with(|v| v.as_pointer()), __base));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_system_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
    #[offset(40)]
    #[byte_size(16)]
    code_: std_error_code,
}
impl std_system_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_system_error>(c"St12system_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
}
impl std_system_error {
    fn delete_virtual(__p: Ptr<std_system_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub fn constructor_1(this: Ptr<Self>, code: std_error_code) {
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_64: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(__tmp_64, {
                    std_error_code::message(
                        LvalueRef::bind(code.as_pointer()),
                        __tmp_64.as_pointer(),
                    )
                })),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, code: std_error_code, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_66: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_65: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_65 = Rc::new(RefCell::new({
                        let mut __s = {
                            let mut r = { (*what.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        };
                        __s.append_chars(
                            (*temporary!(__tmp_66, {
                                std_error_code::message(
                                    LvalueRef::bind(code.as_pointer()),
                                    __tmp_66.as_pointer(),
                                )
                            })
                            .upgrade()
                            .deref())
                            .chars(),
                        );
                        __s
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, mut code: std_error_code, mut what: Ptr<i8>) {
        {
            temporary!(__tmp_67: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_67 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        std_system_error::constructor_1(this.clone(), {
            let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_code::constructor_2(
                __v.as_pointer(),
                value,
                LvalueRef::bind((category).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        what: LvalueRef<Const<Vec<i8>>>,
    ) {
        let category = category.const_cast();
        let what = what.const_cast();
        std_system_error::constructor_2(
            this.clone(),
            {
                let __v: Value<std_error_code> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_error_code::constructor_2(
                    __v.as_pointer(),
                    value,
                    LvalueRef::bind((category).clone()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((what).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: Ptr<i8>,
    ) {
        let category = category.const_cast();
        {
            temporary!(__tmp_68: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                {
                    let __v: Value<std_error_code> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_error_code::constructor_2(
                        __v.as_pointer(),
                        value,
                        LvalueRef::bind((category).clone()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                LvalueRef::bind(temporary!(
                    __tmp_68 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, code_));
    }
    pub fn constructor_8(this: Ptr<Self>, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_3(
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
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write(field!(_a0, code_).cloned());
    }
    pub fn constructor_9(this: Ptr<Self>, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_4(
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
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_.clone() });
    }
}
thread_local!(
    static category_96: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_96.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static category_97: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_97.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pub fn constructor_13_1(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std_filesystem_filesystem_error___state_>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<std_filesystem_filesystem_error___state>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem_filesystem_error___state>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pub fn constructor_10(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_const_std_filesystem_filesystem_error___state_>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_const_std_filesystem_filesystem_error___state_>,
    ) {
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
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_filesystem_filesystem_error___state> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
}
impl Destructible for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_const_std_filesystem_filesystem_error___state_>>,
    ) -> LvalueRef<std_shared_ptr_const_std_filesystem_filesystem_error___state_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_69: Value<std_shared_ptr_const_std_filesystem_filesystem_error___state_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_const_std_filesystem_filesystem_error___state_::swap ( LvalueRef::bind(temporary!(__tmp_69, std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_10(__tmp_69.as_pointer(), LvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std_filesystem_filesystem_error___state>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(  { std_shared_ptr_std_filesystem_filesystem_error___state_::__new_block_40_struct_std_filesystem_filesystem_error___state ( (p ).clone() , FalseType , ) }   );
        {
            std_shared_ptr_std_filesystem_filesystem_error___state_::__share_this_44_struct_std_filesystem_filesystem_error___state ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_filesystem_filesystem_error___state_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem_filesystem_error___state>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {
    fn __new_block_40_struct_std_filesystem_filesystem_error___state(
        mut p: Ptr<std_filesystem_filesystem_error___state>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(96usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std_filesystem_filesystem_error___state_  as ZeroInitialization>::zero_init()); std___pointer_block_std_filesystem_filesystem_error___state_::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = (p).clone();
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_struct_std_filesystem_filesystem_error___state_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std_filesystem_filesystem_error___state>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_struct_std_filesystem_filesystem_error___state(
        this: LvalueRef<Self>,
        mut p: Ptr<std_filesystem_filesystem_error___state>,
    ) {
        let this = this.as_pointer();
        {
            std_shared_ptr_std_filesystem_filesystem_error___state_::__share_43_struct_std_filesystem_filesystem_error___state_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std_filesystem___cpp2rust_directory>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(  { std_shared_ptr_std_filesystem___cpp2rust_directory_::__new_block_40_class_std_filesystem___cpp2rust_directory ( (p ).clone() , FalseType , ) }   );
        {
            std_shared_ptr_std_filesystem___cpp2rust_directory_::__share_this_44_class_std_filesystem___cpp2rust_directory ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem___cpp2rust_directory>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<std_filesystem___cpp2rust_directory>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) {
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
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_70: Value<std_shared_ptr_std_filesystem___cpp2rust_directory_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_70 = Rc::new(RefCell::new(
                            <std_shared_ptr_std_filesystem___cpp2rust_directory_>::default()
                        ))
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<std_filesystem___cpp2rust_directory> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_filesystem___cpp2rust_directory> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, pointer_).cloned()).is_null());
    }
    fn __new_block_40_class_std_filesystem___cpp2rust_directory(
        mut p: Ptr<std_filesystem___cpp2rust_directory>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(80usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std_filesystem___cpp2rust_directory_  as ZeroInitialization>::zero_init()); std___pointer_block_std_filesystem___cpp2rust_directory_::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = (p).clone();
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_class_std_filesystem___cpp2rust_directory_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std_filesystem___cpp2rust_directory>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_class_std_filesystem___cpp2rust_directory(
        this: LvalueRef<Self>,
        mut p: Ptr<std_filesystem___cpp2rust_directory>,
    ) {
        let this = this.as_pointer();
        {
            std_shared_ptr_std_filesystem___cpp2rust_directory_::__share_43_class_std_filesystem___cpp2rust_directory_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    ) -> LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_71: Value<std_shared_ptr_std_filesystem___cpp2rust_directory_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_71,
                        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_10(
                            __tmp_71.as_pointer(),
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
impl MoveAssignable for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) -> LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_72: Value<std_shared_ptr_std_filesystem___cpp2rust_directory_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_72,
                        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_12(
                            __tmp_72.as_pointer(),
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
impl Default for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn default() -> Self {
        {
            std_shared_ptr_std_filesystem___cpp2rust_directory_ {
                pointer_: Ptr::<std_filesystem___cpp2rust_directory>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std_filesystem___cpp2rust_directory_stack>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(  { std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::__new_block_40_struct_std_filesystem___cpp2rust_directory_stack ( (p ).clone() , FalseType , ) }   );
        {
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::__share_this_44_struct_std_filesystem___cpp2rust_directory_stack ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem___cpp2rust_directory_stack>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<std_filesystem___cpp2rust_directory_stack>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>,
    ) {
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
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_73: Value<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_73 = Rc::new(RefCell::new(
                            <std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>::default()
                        ))
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<std_filesystem___cpp2rust_directory_stack> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_filesystem___cpp2rust_directory_stack> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, pointer_).cloned()).is_null());
    }
    fn __new_block_40_struct_std_filesystem___cpp2rust_directory_stack(
        mut p: Ptr<std_filesystem___cpp2rust_directory_stack>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(32usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std_filesystem___cpp2rust_directory_stack_  as ZeroInitialization>::zero_init()); std___pointer_block_std_filesystem___cpp2rust_directory_stack_::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = (p).clone();
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_struct_std_filesystem___cpp2rust_directory_stack_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std_filesystem___cpp2rust_directory_stack>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_struct_std_filesystem___cpp2rust_directory_stack(
        this: LvalueRef<Self>,
        mut p: Ptr<std_filesystem___cpp2rust_directory_stack>,
    ) {
        let this = this.as_pointer();
        {
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::__share_43_struct_std_filesystem___cpp2rust_directory_stack_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>>,
    ) -> LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_74: Value<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_74,
                        std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::constructor_10(
                            __tmp_74.as_pointer(),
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
impl MoveAssignable for std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>,
    ) -> LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_75: Value<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_75,
                        std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::constructor_12(
                            __tmp_75.as_pointer(),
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
impl Default for std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {
    fn default() -> Self {
        {
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {
                pointer_: Ptr::<std_filesystem___cpp2rust_directory_stack>::null(),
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std_filesystem_filesystem_error___state_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem_filesystem_error___state>,
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_filesystem_filesystem_error___state_>(
            c"St15__pointer_blockINSt10filesystem16filesystem_error7__stateEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem_filesystem_error___state_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem_filesystem_error___state_,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___pointer_block_std_filesystem_filesystem_error___state_,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem_filesystem_error___state_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem_filesystem_error___state_,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem_filesystem_error___state_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem_filesystem_error___state_,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std_filesystem_filesystem_error___state_::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___pointer_block_std_filesystem_filesystem_error___state_>(
                        offset_of_field!(
                            std___pointer_block_std_filesystem_filesystem_error___state_,
                            __base
                        ),
                    ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std_filesystem_filesystem_error___state_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std_filesystem_filesystem_error___state>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std_filesystem_filesystem_error___state_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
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
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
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
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std_filesystem___cpp2rust_directory_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem___cpp2rust_directory>,
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
            c"St15__pointer_blockINSt10filesystem20__cpp2rust_directoryEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem___cpp2rust_directory_,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                )
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem___cpp2rust_directory_,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem___cpp2rust_directory_,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std_filesystem___cpp2rust_directory_::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                        offset_of_field!(
                            std___pointer_block_std_filesystem___cpp2rust_directory_,
                            __base
                        ),
                    ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std_filesystem___cpp2rust_directory_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std_filesystem___cpp2rust_directory>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std_filesystem___cpp2rust_directory_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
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
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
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
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std_filesystem___cpp2rust_directory_stack_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem___cpp2rust_directory_stack>,
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_stack_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_filesystem___cpp2rust_directory_stack_>(
            c"St15__pointer_blockINSt10filesystem26__cpp2rust_directory_stackEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem___cpp2rust_directory_stack_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem___cpp2rust_directory_stack_,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___pointer_block_std_filesystem___cpp2rust_directory_stack_,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem___cpp2rust_directory_stack_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem___cpp2rust_directory_stack_,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem___cpp2rust_directory_stack_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem___cpp2rust_directory_stack_,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std_filesystem___cpp2rust_directory_stack_::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std_filesystem___cpp2rust_directory_stack_>(offset_of_field!(std___pointer_block_std_filesystem___cpp2rust_directory_stack_, __base))), )
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_stack_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_stack_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std_filesystem___cpp2rust_directory_stack_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_stack_ {
    fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_stack_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_stack_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std_filesystem___cpp2rust_directory_stack>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_stack_::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std_filesystem___cpp2rust_directory_stack_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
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
            &std___pointer_block_std_filesystem___cpp2rust_directory_stack_::__VTABLE_0,
        ));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_stack_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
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
            &std___pointer_block_std_filesystem___cpp2rust_directory_stack_::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {}
pub fn make_shared_98(
    __return: Ptr<std_shared_ptr_std_filesystem_filesystem_error___state_>,
    args_0: RvalueRef<std_filesystem_path>,
    args_1: RvalueRef<std_filesystem_path>,
    args_2: RvalueRef<Vec<i8>>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let mut p: Ptr<std_filesystem_filesystem_error___state> = {
        let __p = Ptr::alloc(
            <std_filesystem_filesystem_error___state as ZeroInitialization>::zero_init(),
        );
        std_filesystem_filesystem_error___state::constructor_1(
            __p.clone(),
            LvalueRef::bind((args_0).clone()),
            LvalueRef::bind((args_1).clone()),
            LvalueRef::bind((args_2).clone()),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn make_shared_99(
    __return: Ptr<std_shared_ptr_std_filesystem_filesystem_error___state_>,
    args_0: LvalueRef<Const<std_filesystem_path>>,
    args_1: RvalueRef<std_filesystem_path>,
    args_2: RvalueRef<Vec<i8>>,
) {
    let args_0 = args_0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let mut p: Ptr<std_filesystem_filesystem_error___state> = {
        let __p = Ptr::alloc(
            <std_filesystem_filesystem_error___state as ZeroInitialization>::zero_init(),
        );
        std_filesystem_filesystem_error___state::constructor_1(
            __p.clone(),
            LvalueRef::bind((args_0).clone()),
            LvalueRef::bind((args_1).clone()),
            LvalueRef::bind((args_2).clone()),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn make_shared_100(
    __return: Ptr<std_shared_ptr_std_filesystem_filesystem_error___state_>,
    args_0: LvalueRef<Const<std_filesystem_path>>,
    args_1: LvalueRef<Const<std_filesystem_path>>,
    args_2: RvalueRef<Vec<i8>>,
) {
    let args_0 = args_0.const_cast();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    let mut p: Ptr<std_filesystem_filesystem_error___state> = {
        let __p = Ptr::alloc(
            <std_filesystem_filesystem_error___state as ZeroInitialization>::zero_init(),
        );
        std_filesystem_filesystem_error___state::constructor_1(
            __p.clone(),
            LvalueRef::bind((args_0).clone()),
            LvalueRef::bind((args_1).clone()),
            LvalueRef::bind((args_2).clone()),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn make_shared_101(
    __return: Ptr<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    args_0: LvalueRef<Const<std_filesystem_path>>,
    args_1: RvalueRef<bool>,
    args_2: LvalueRef<std_error_code>,
) {
    let args_0 = args_0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let mut p: Ptr<std_filesystem___cpp2rust_directory> = {
        let __p =
            Ptr::alloc(<std_filesystem___cpp2rust_directory as ZeroInitialization>::zero_init());
        std_filesystem___cpp2rust_directory::constructor_1(
            __p.clone(),
            LvalueRef::bind((args_0).clone()),
            args_1.read(),
            LvalueRef::bind((args_2).clone()),
        );
        __p
    };
    std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn make_shared_102(__return: Ptr<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>) {
    let mut p: Ptr<std_filesystem___cpp2rust_directory_stack> = {
        let __p = Ptr::alloc(
            <std_filesystem___cpp2rust_directory_stack as ZeroInitialization>::zero_init(),
        );
        std_filesystem___cpp2rust_directory_stack::constructor_1(__p.clone());
        __p
    };
    std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn operator_eq_103(
    a: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    b: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        { std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind((a).clone())) }
    } == {
        { std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind((b).clone())) }
    };
}
pub fn operator_eq_104(
    a: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>>,
    b: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        {
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::get(LvalueRef::bind(
                (a).clone(),
            ))
        }
    } == {
        {
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::get(LvalueRef::bind(
                (b).clone(),
            ))
        }
    };
}
pub fn operator_eq_105(
    p: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_shared_ptr_std_filesystem___cpp2rust_directory_::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn operator_eq_106(
    p: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::to_bool(LvalueRef::bind(
            (p).clone(),
        ))
    });
}
thread_local!(
    pub static preferred_separator_107: Value<i8> = Rc::new(RefCell::new('/' as i8));
);
pub type std_filesystem_path_format = u8;
pub const std_filesystem_path_format_native_format: std_filesystem_path_format = 0;
pub const std_filesystem_path_format_generic_format: std_filesystem_path_format = 1;
pub const std_filesystem_path_format_auto_format: std_filesystem_path_format = 2;
pub fn operator_div_108(
    __return: Ptr<std_filesystem_path>,
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    let result: Ptr<std_filesystem_path> = __return.clone();
    __return.write((*a.upgrade().deref()).clone());
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    std_filesystem_path::operator_div_assign(
        LvalueRef::bind((result).clone()),
        LvalueRef::bind((b).clone()),
    );
    _returned_result.release();
    return;
}
pub fn operator_eq_109(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_61(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) == 0;
}
pub fn operator_cmp_110(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            std_filesystem_path::compare_61(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        }),
        &(0),
    ));
}
pub fn operator_shl_111(
    os: LvalueRef<Stream>,
    p: LvalueRef<Const<std_filesystem_path>>,
) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    let p = p.const_cast();
    return LvalueRef::bind({
        let mut __tmp_76 = {
            {
                let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    std_filesystem_path::__cpp2rust_quoted(
                        LvalueRef::bind((p).clone()),
                        __v.as_pointer(),
                    )
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        os.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_76)));
        (os).clone()
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct std_filesystem_path {
    #[offset(0)]
    #[byte_size(32)]
    pathname_: Vec<i8>,
}
impl std_filesystem_path {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, pathname_).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, pathname_)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_filesystem_path>) {
        let other = other.as_pointer();
        field!(this, pathname_)
            .write(field!(other, pathname_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, pathname_)));
            }
        });
        field!(other, pathname_).with_mut(|__b0| {
            (*__b0).clear();
            (*__b0).push(0)
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        s: RvalueRef<Vec<i8>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_pointer();
        field!(this, pathname_).write(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, pathname_)));
            }
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        field!(this, pathname_).write((*s.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, pathname_)));
            }
        });
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        s: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(s));
        {
            temporary!(__tmp_77: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_77 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_112(
                    field_ptr!(this, pathname_),
                    LvalueRef::bind(s.as_pointer()),
                    LvalueRef::bind(__tmp_77.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, pathname_)));
            }
        });
    }
    pub fn constructor_7(this: Ptr<Self>, mut s: Ptr<i8>, mut _a1: std_filesystem_path_format) {
        field!(this, pathname_).write({
            let mut __bytes = (s).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, pathname_)));
            }
        });
    }
    pub fn constructor_8(this: Ptr<Self>, mut s: Ptr<i32>, mut _a1: std_filesystem_path_format) {
        {
            temporary!(__tmp_79: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_78: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_78, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_78.as_pointer(), (s ).clone() , LvalueRef::bind(temporary!(__tmp_79 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                std_filesystem_path::__cpp2rust_encode(
                    field_ptr!(this, pathname_),
                    LvalueRef::bind(__tmp_78.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, pathname_)));
            }
        });
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        {
            std_filesystem_path::__cpp2rust_encode(
                field_ptr!(this, pathname_),
                LvalueRef::bind((s).clone()),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, pathname_)));
            }
        });
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        s: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(s));
        {
            temporary!(__tmp_81: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_80: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_80, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_14_3(__tmp_80.as_pointer(), LvalueRef::bind(s .as_pointer() ), LvalueRef::bind(temporary!(__tmp_81 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                std_filesystem_path::__cpp2rust_encode(
                    field_ptr!(this, pathname_),
                    LvalueRef::bind(__tmp_80.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, pathname_)));
            }
        });
    }
    pub fn constructor_11(this: Ptr<Self>, mut s: Ptr<u16>, mut _a1: std_filesystem_path_format) {
        std_filesystem_path::constructor_13(
            this.clone(),
            {
                let __v: Value<std_basic_string_view_char16_t__std_char_traits_char16_t__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_4(
                    __v.as_pointer(),
                    (s).clone(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            std_filesystem_path_format_auto_format,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        s: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        std_filesystem_path::constructor_13(
            this.clone(),
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::to_std_basic_string_view_char16_t__std_char_traits_char16_t__ ( LvalueRef::bind((s ).clone()) , )
            },
            std_filesystem_path_format_auto_format,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_13(
        this: Ptr<Self>,
        s: std_basic_string_view_char16_t__std_char_traits_char16_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_char16_t__std_char_traits_char16_t__> =
            Rc::new(RefCell::new(s));
        field!(this, pathname_).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, pathname_)));
            }
        });
        object!(wide, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        {
            let mut i: usize = 0_usize;
            'loop_: while i
                < ({
                    std_basic_string_view_char16_t__std_char_traits_char16_t__::size(
                        LvalueRef::bind(s.as_pointer()),
                    )
                })
            {
                'for_body: {
                    let mut c: u32 = (({
                        std_basic_string_view_char16_t__std_char_traits_char16_t__::operator_index(
                            LvalueRef::bind(s.as_pointer()),
                            i,
                        )
                    })
                    .const_cast()
                    .read()) as u32;
                    if (c >= 55296_u32)
                        && (c < 56320_u32)
                        && ((i).wrapping_add(1_usize)
                            < ({
                                std_basic_string_view_char16_t__std_char_traits_char16_t__::size(
                                    LvalueRef::bind(s.as_pointer()),
                                )
                            }))
                    {
                        c = ( ( 65536_u32 ) . wrapping_add (     ( ( c ) . wrapping_sub ( 55296_u32 ) ) << 10     ) ) . wrapping_add (   (   ( ((  { std_basic_string_view_char16_t__std_char_traits_char16_t__ :: operator_index ( LvalueRef::bind(s .as_pointer() ) ,  *i .prefix_inc()  , ) }   ).const_cast().read()) as i32 ) - 56320   ) as u32   ) ;
                    }
                    ({
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(wide .as_pointer() ) ,   c as i32   , )
                    });
                }
                i.prefix_inc();
            }
        }
        {
            temporary!(__tmp_82: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                field!(this, pathname_).write(
                    (temporary!(__tmp_82, {
                        std_filesystem_path::__cpp2rust_encode(
                            __tmp_82.as_pointer(),
                            LvalueRef::bind(wide.as_pointer()),
                        )
                    }))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                );
            }
        };
    }
    pub fn constructor_14(this: Ptr<Self>, mut s: Ptr<u32>, mut _a1: std_filesystem_path_format) {
        std_filesystem_path::constructor_16(
            this.clone(),
            {
                let __v: Value<std_basic_string_view_char32_t__std_char_traits_char32_t__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_4(
                    __v.as_pointer(),
                    (s).clone(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            std_filesystem_path_format_auto_format,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_15(
        this: Ptr<Self>,
        s: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        std_filesystem_path::constructor_16(
            this.clone(),
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::to_std_basic_string_view_char32_t__std_char_traits_char32_t__ ( LvalueRef::bind((s ).clone()) , )
            },
            std_filesystem_path_format_auto_format,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_16(
        this: Ptr<Self>,
        s: std_basic_string_view_char32_t__std_char_traits_char32_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_char32_t__std_char_traits_char32_t__> =
            Rc::new(RefCell::new(s));
        {
            temporary!(__tmp_84: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_83: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_83, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_2(__tmp_83.as_pointer(),   { std_basic_string_view_char32_t__std_char_traits_char32_t__::begin ( LvalueRef::bind(s .as_pointer() ) , ) }   ,   { std_basic_string_view_char32_t__std_char_traits_char32_t__::end ( LvalueRef::bind(s .as_pointer() ) , ) }   , LvalueRef::bind(temporary!(__tmp_84 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                std_filesystem_path::__cpp2rust_encode(
                    field_ptr!(this, pathname_),
                    LvalueRef::bind(__tmp_83.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, pathname_)));
            }
        });
    }
    pub fn constructor_17(
        this: Ptr<Self>,
        s: std_basic_string_view_char8_t__std_char_traits_char8_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_char8_t__std_char_traits_char8_t__> =
            Rc::new(RefCell::new(s));
        {
            temporary!(__tmp_85: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_85 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_113(
                    field_ptr!(this, pathname_),
                    {
                        std_basic_string_view_char8_t__std_char_traits_char8_t__::begin(
                            LvalueRef::bind(s.as_pointer()),
                        )
                    },
                    {
                        std_basic_string_view_char8_t__std_char_traits_char8_t__::end(
                            LvalueRef::bind(s.as_pointer()),
                        )
                    },
                    LvalueRef::bind(__tmp_85.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, pathname_)));
            }
        });
    }
    pub fn constructor_18(this: Ptr<Self>, mut s: Ptr<u8>, mut _a1: std_filesystem_path_format) {
        field!(this, pathname_).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, pathname_)));
            }
        });
        'loop_: while ((s.read()) as i32) != 0 {
            'for_body: {
                {
                    let mut __tmp_86 = { (s.read()) as i8 };
                    field!(this, pathname_).with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_86);
                        (*__b0).push(0)
                    })
                };
            }
            s.prefix_inc();
        }
    }
    pub fn constructor_19(
        this: Ptr<Self>,
        s: LvalueRef<
            Const<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        {
            temporary!(__tmp_87: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_87 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_113(
                    field_ptr!(this, pathname_),
                    {
                        std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::begin_25 ( LvalueRef::bind((s ).clone()) , )
                    },
                    {
                        std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::end_27 ( LvalueRef::bind((s ).clone()) , )
                    },
                    LvalueRef::bind(__tmp_87.as_pointer()),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, pathname_)));
            }
        });
    }
    pub fn operator_assign_23(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<i8>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.as_pointer();
        {
            field!(this, pathname_).write(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_24(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.const_cast();
        {
            field!(this, pathname_).write({ (*s.upgrade().deref()).clone() });
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_25(
        this: LvalueRef<Self>,
        mut s: Ptr<i8>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        {
            let __s = (s).to_c_bytes();
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_26(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<i8>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.as_pointer();
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_assign_23(
                    LvalueRef::bind((this).clone()),
                    RvalueRef::bind((s).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn assign_27(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.const_cast();
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_assign_24(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((s).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn assign_28(this: LvalueRef<Self>, mut s: Ptr<i8>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({ std_filesystem_path::operator_assign_25(LvalueRef::bind((this).clone()), s) })
                .as_pointer(),
        );
    }
    pub fn operator_div_assign(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let p = p.const_cast();
        if ({ std_filesystem_path::is_absolute(LvalueRef::bind((p).clone())) })
            || ({ std_filesystem_path::empty(LvalueRef::bind(this.clone())) })
        {
            return LvalueRef::bind((assign!(*this = p)).as_pointer());
        }
        if { std_filesystem_path::has_filename(LvalueRef::bind(this.clone())) } {
            field!(this, pathname_).with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push('/' as i8);
                (*__b0).push(0)
            });
        }
        {
            let mut __tmp_88 = { field!(p, pathname_).cloned() };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_88).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn append(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let p = p.const_cast();
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_div_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((p).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_add_assign_33(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let p = p.const_cast();
        {
            let mut __tmp_89 = { field!(p, pathname_).cloned() };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_89).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_34(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.const_cast();
        {
            let mut __tmp_90 = { (*s.upgrade().deref()).clone() };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_90).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_35(
        this: LvalueRef<Self>,
        s: std_basic_string_view_char__std_char_traits_char__,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(s));
        {
            basic_string_operator_PlusEqual_114(
                LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
                LvalueRef::bind(s.as_pointer()),
            )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_36(
        this: LvalueRef<Self>,
        mut s: Ptr<i8>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        {
            let __s = (s).to_c_bytes();
            field!(this, pathname_).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_37(
        this: LvalueRef<Self>,
        mut c: i8,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        {
            let mut __tmp_91 = { c };
            field!(this, pathname_).with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_91);
                (*__b0).push(0)
            })
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn concat(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let p = p.const_cast();
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_add_assign_33(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((p).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, pathname_).with_mut(|__b0| {
            (*__b0).clear();
            (*__b0).push(0)
        });
    }
    pub fn make_preferred(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn remove_filename(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        {
            throwing_basic_string_erase_115(
                LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
                { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) },
                usize::MAX,
            )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_filename(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let replacement = replacement.const_cast();
        {
            std_filesystem_path::remove_filename(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_div_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((replacement).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn replace_extension(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let replacement = replacement.const_cast();
        let mut position: usize =
            { std_filesystem_path::extension_position(LvalueRef::bind(this.clone())) };
        if position != usize::MAX {
            {
                throwing_basic_string_erase_115(
                    LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
                    position,
                    usize::MAX,
                )
            };
        }
        if (!({ std_filesystem_path::empty(LvalueRef::bind((replacement).clone())) }))
            && (((vec_elem!(replacement, pathname_, 0_usize).read()) as i32)
                != (('.' as i8) as i32))
        {
            field!(this, pathname_).with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push('.' as i8);
                (*__b0).push(0)
            });
        }
        {
            let mut __tmp_92 = { field!(replacement, pathname_).cloned() };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_92).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_filesystem_path>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            basic_string_swap_116(
                LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
                LvalueRef::bind(field_ref!(other, pathname_).as_pointer()),
            )
        };
    }
    pub fn native(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ref!(this, pathname_).as_pointer());
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, pathname_).decay();
    }
    pub fn to_Veci8(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).pathname_).clone());
        return;
    }
    pub fn string(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).pathname_).clone());
        return;
    }
    pub fn generic_string(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return .write ( { temporary!(__tmp_93: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));field!( temporary!(__tmp_93,   { std_filesystem_path::generic ( LvalueRef::bind(this.clone()) , __tmp_93.as_pointer() , ) }   )  , pathname_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) } ) ;
        return;
    }
    pub fn wstring(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    ) {
        let this = this.const_cast();
        {
            std_filesystem_path::__cpp2rust_decode(
                __return.clone(),
                LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
            )
        };
        return;
    }
    pub fn generic_wstring(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_94: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_filesystem_path::wstring(
                    LvalueRef::bind(temporary!(__tmp_94, {
                        std_filesystem_path::generic(
                            LvalueRef::bind(this.clone()),
                            __tmp_94.as_pointer(),
                        )
                    })),
                    __return.clone(),
                )
            }
        };
        return;
    }
    pub fn u16string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let this = this.const_cast();
        let result: Ptr<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        > = __return.clone();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_1(__return.clone()) ;
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        {
            temporary!(__tmp_95: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __range2: Ptr<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            > = temporary!(__tmp_95, {
                std_filesystem_path::wstring(LvalueRef::bind(this.clone()), __tmp_95.as_pointer())
            });
            let __begin2: Value<Ptr<i32>> = Rc::new(RefCell::new({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind((__range2 ).clone()) , )
            }));
            let __end2: Value<Ptr<i32>> = Rc::new(RefCell::new({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26(
                    LvalueRef::bind((__range2).clone()),
                )
            }));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let mut c: i32 = (*__begin2.borrow()).read();
                let mut code: u32 = c as u32;
                if code >= 65536_u32 {
                    code = { (code).wrapping_sub(65536_u32) };
                    {
                        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind((result ).clone()) ,   ( ( 55296_u32 ) . wrapping_add (     code >> 10     ) ) as u16   , )
                    };
                    code = (56320_u32).wrapping_add(code & 1023_u32);
                }
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind((result ).clone()) ,   code as u16   , )
                });
            }
        }
        _returned_result.release();
        return;
    }
    pub fn generic_u16string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_96: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_filesystem_path::u16string(
                    LvalueRef::bind(temporary!(__tmp_96, {
                        std_filesystem_path::generic(
                            LvalueRef::bind(this.clone()),
                            __tmp_96.as_pointer(),
                        )
                    })),
                    __return.clone(),
                )
            }
        };
        return;
    }
    pub fn u32string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) {
        let this = this.const_cast();
        object!(
            wide,
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            |wide| ({ std_filesystem_path::wstring(LvalueRef::bind(this.clone()), wide.clone(),) })
        );
        {
            temporary!(__tmp_97: Value<CxxAllocator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_12_1(__return.clone(),   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(wide .as_pointer() ) , ) }   ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(wide .as_pointer() ) , ) }   , LvalueRef::bind(temporary!(__tmp_97 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        };
        return;
    }
    pub fn generic_u32string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_98: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_filesystem_path::u32string(
                    LvalueRef::bind(temporary!(__tmp_98, {
                        std_filesystem_path::generic(
                            LvalueRef::bind(this.clone()),
                            __tmp_98.as_pointer(),
                        )
                    })),
                    __return.clone(),
                )
            }
        };
        return;
    }
    pub fn u8string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_99: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_100: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_101: Value<CxxAllocator<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::constructor_12_1(__return.clone(), ParameterObject::bind(temporary!(__tmp_99 = Rc::new(RefCell::new(RandomAccessIterator::Vec( field_ref!(this , pathname_).decay()  ) )))) , ParameterObject::bind(temporary!(__tmp_100 = Rc::new(RefCell::new(RandomAccessIterator::Vec((field_ref!(this , pathname_).decay() ).to_last()) )))) , LvalueRef::bind(temporary!(__tmp_101 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        };
        return;
    }
    pub fn generic_u8string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_102: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_filesystem_path::u8string(
                    LvalueRef::bind(temporary!(__tmp_102, {
                        std_filesystem_path::generic(
                            LvalueRef::bind(this.clone()),
                            __tmp_102.as_pointer(),
                        )
                    })),
                    __return.clone(),
                )
            }
        };
        return;
    }
    pub fn compare_62(this: LvalueRef<Const<Self>>, s: LvalueRef<Const<Vec<i8>>>) -> i32 {
        let this = this.const_cast();
        let s = s.const_cast();
        return {
            temporary!(__tmp_103: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_103,
                    std_filesystem_path::constructor_5(
                        __tmp_103.as_pointer(),
                        LvalueRef::bind((s).clone()),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_61(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_103.as_pointer()),
                )
            }
        };
    }
    pub fn compare_63(
        this: LvalueRef<Const<Self>>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.const_cast();
        return {
            temporary!(__tmp_104: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_104,
                    std_filesystem_path::constructor_6(
                        __tmp_104.as_pointer(),
                        (s).clone(),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_61(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_104.as_pointer()),
                )
            }
        };
    }
    pub fn compare_64(this: LvalueRef<Const<Self>>, mut s: Ptr<i8>) -> i32 {
        let this = this.const_cast();
        return {
            temporary!(__tmp_105: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_105,
                    std_filesystem_path::constructor_7(
                        __tmp_105.as_pointer(),
                        (s).clone(),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_61(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_105.as_pointer()),
                )
            }
        };
    }
    pub fn root_name(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        std_filesystem_path::constructor_1(__return.clone());
        return;
    }
    pub fn root_directory(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        if { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) } {
            std_filesystem_path::constructor_7(
                __return.clone(),
                Ptr::<i8>::from_string_literal(b"/"),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_1(__return.clone());
        };
        return;
    }
    pub fn root_path(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        {
            std_filesystem_path::root_directory(LvalueRef::bind(this.clone()), __return.clone())
        };
        return;
    }
    pub fn relative_path(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        {
            temporary!(__tmp_106: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_filesystem_path::constructor_4(
                __return.clone(),
                RvalueRef::bind(temporary!(__tmp_106, {
                    throwing_basic_string_substr_117(
                        __tmp_106.as_pointer(),
                        LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
                        { std_filesystem_path::relative_position(LvalueRef::bind(this.clone())) },
                        usize::MAX,
                    )
                })),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub fn parent_path(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        if !({ std_filesystem_path::has_relative_path(LvalueRef::bind(this.clone())) }) {
            __return.write((*this.upgrade().deref()).clone());
            return;
        }
        let mut end: usize =
            { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) };
        'loop_: while (end > 0_usize)
            && (((vec_elem!(this, pathname_, (end).wrapping_sub(1_usize)).read()) as i32)
                == (('/' as i8) as i32))
        {
            end.prefix_dec();
        }
        {
            temporary!(__tmp_107: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if (end == 0_usize)
                && ({ std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) })
            {
                std_filesystem_path::constructor_7(
                    __return.clone(),
                    Ptr::<i8>::from_string_literal(b"/"),
                    std_filesystem_path_format_auto_format,
                );
            } else {
                std_filesystem_path::constructor_4(
                    __return.clone(),
                    RvalueRef::bind(temporary!(__tmp_107, {
                        throwing_basic_string_substr_117(
                            __tmp_107.as_pointer(),
                            LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
                            0_usize,
                            end,
                        )
                    })),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub fn filename(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        {
            temporary!(__tmp_108: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_filesystem_path::constructor_4(
                __return.clone(),
                RvalueRef::bind(temporary!(__tmp_108, {
                    throwing_basic_string_substr_117(
                        __tmp_108.as_pointer(),
                        LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
                        { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) },
                        usize::MAX,
                    )
                })),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub fn stem(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        let mut start: usize =
            { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) };
        let mut end: usize =
            { std_filesystem_path::extension_position(LvalueRef::bind(this.clone())) };
        {
            temporary!(__tmp_109: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_filesystem_path::constructor_4(
                __return.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_109,
                    if end == usize::MAX {
                        {
                            throwing_basic_string_substr_117(
                                __tmp_109.as_pointer(),
                                LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
                                start,
                                usize::MAX,
                            )
                        };
                    } else {
                        {
                            throwing_basic_string_substr_117(
                                __tmp_109.as_pointer(),
                                LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
                                start,
                                (end).wrapping_sub(start),
                            )
                        };
                    }
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub fn extension(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        let mut start: usize =
            { std_filesystem_path::extension_position(LvalueRef::bind(this.clone())) };
        {
            temporary!(__tmp_110: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if start == usize::MAX {
                std_filesystem_path::constructor_1(__return.clone());
            } else {
                std_filesystem_path::constructor_4(
                    __return.clone(),
                    RvalueRef::bind(temporary!(__tmp_110, {
                        throwing_basic_string_substr_117(
                            __tmp_110.as_pointer(),
                            LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
                            start,
                            usize::MAX,
                        )
                    })),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((*this.upgrade().deref()).pathname_).len() <= 1;
    }
    pub fn has_root_name(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn has_root_directory(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (!(((*this.upgrade().deref()).pathname_).len() <= 1))
            && (((vec_elem!(this, pathname_, 0_usize).read()) as i32) == (('/' as i8) as i32));
    }
    pub fn has_root_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) };
    }
    pub fn has_relative_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_path::relative_position(LvalueRef::bind(this.clone())) })
            != (((*this.upgrade().deref()).pathname_).len() - 1);
    }
    pub fn has_parent_path(this: LvalueRef<Const<Self>>) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return {
            temporary!(__tmp_111: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                std_filesystem_path::empty(LvalueRef::bind(temporary!(__tmp_111, {
                    std_filesystem_path::parent_path(
                        LvalueRef::bind(this.clone()),
                        __tmp_111.as_pointer(),
                    )
                })))
            })
        };
    }
    pub fn has_filename(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) })
            != (((*this.upgrade().deref()).pathname_).len() - 1);
    }
    pub fn has_stem(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { std_filesystem_path::has_filename(LvalueRef::bind(this.clone())) };
    }
    pub fn has_extension(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_path::extension_position(LvalueRef::bind(this.clone())) })
            != usize::MAX;
    }
    pub fn is_absolute(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) };
    }
    pub fn is_relative(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({ std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) });
    }
    pub fn lexically_proximate(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_filesystem_path>,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.const_cast();
        let base = base.const_cast();
        object!(result, std_filesystem_path, |result| ({
            std_filesystem_path::lexically_relative(
                LvalueRef::bind(this.clone()),
                result.clone(),
                LvalueRef::bind((base).clone()),
            )
        }));
        __return.write(
            if { std_filesystem_path::empty(LvalueRef::bind(result.as_pointer())) } {
                (*this.upgrade().deref()).clone()
            } else {
                (*result.borrow()).clone()
            },
        );
        return;
    }
    pub fn __cpp2rust_quoted(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(
            vec!['\"' as i8; (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        ));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (((*this.upgrade().deref()).pathname_).len() - 1) {
                'for_body: {
                    if (((vec_elem!(this, pathname_, i).read()) as i32) == (('\"' as i8) as i32))
                        || (((vec_elem!(this, pathname_, i).read()) as i32)
                            == (('\\' as i8) as i32))
                    {
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push('\\' as i8);
                            (*__b0).push(0)
                        });
                    }
                    {
                        let mut __tmp_112 = { vec_elem!(this, pathname_, i).read() };
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push(__tmp_112);
                            (*__b0).push(0)
                        })
                    };
                }
                i.prefix_inc();
            }
        }
        result.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).push('\"' as i8);
            (*__b0).push(0)
        });
        __return.write((*result.borrow_mut()).take_chars());
        return;
    }
    fn filename_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut separator: usize =
            ((*this.upgrade().deref()).pathname_).rfind_chars(&['/' as i8], usize::MAX);
        return if separator == usize::MAX {
            0_usize
        } else {
            (separator).wrapping_add(1_usize)
        };
    }
    fn extension_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut start: usize =
            { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) };
        let mut dot: usize =
            ((*this.upgrade().deref()).pathname_).rfind_chars(&['.' as i8], usize::MAX);
        if (dot == usize::MAX)
            || (dot <= start)
            || ((dot == (start).wrapping_add(1_usize))
                && (((vec_elem!(this, pathname_, start).read()) as i32) == (('.' as i8) as i32))
                && ((dot).wrapping_add(1_usize)
                    == (((*this.upgrade().deref()).pathname_).len() - 1)))
        {
            return usize::MAX;
        }
        return dot;
    }
    fn relative_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut position: usize = 0_usize;
        'loop_: while (position < (((*this.upgrade().deref()).pathname_).len() - 1))
            && (((vec_elem!(this, pathname_, position).read()) as i32) == (('/' as i8) as i32))
        {
            position.prefix_inc();
        }
        return position;
    }
    fn __cpp2rust_encode(
        __return: Ptr<Vec<i8>>,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) {
        let s = s.const_cast();
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let mut i: usize = 0_usize;
            'loop_: while { i }
                < {
                    {
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind((s ).clone()) , )
                    }
                }
            {
                'for_body: {
                    let mut c : u32 =   ((  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_49 ( LvalueRef::bind((s ).clone()) , i , ) }   ).const_cast().read()) as u32   ;
                    if c < 128_u32 {
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push(c as i8);
                            (*__b0).push(0)
                        });
                        break 'for_body;
                    }
                    if c < 2048_u32 {
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push((192_u32 | (c >> 6)) as i8);
                            (*__b0).push(0)
                        });
                    } else {
                        if c < 65536_u32 {
                            result.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).push((224_u32 | (c >> 12)) as i8);
                                (*__b0).push(0)
                            });
                        } else {
                            result.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).push((240_u32 | (c >> 18)) as i8);
                                (*__b0).push(0)
                            });
                            result.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).push((128_u32 | ((c >> 12) & 63_u32)) as i8);
                                (*__b0).push(0)
                            });
                        }
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push((128_u32 | ((c >> 6) & 63_u32)) as i8);
                            (*__b0).push(0)
                        });
                    }
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push((128_u32 | (c & 63_u32)) as i8);
                        (*__b0).push(0)
                    });
                }
                i.prefix_inc();
            }
        }
        __return.write((*result.borrow_mut()).take_chars());
        return;
    }
    fn generic(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let __begin2: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                RandomAccessIterator::Vec(field_ref!(this, pathname_).decay()),
            ));
            let __end2: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                RandomAccessIterator::Vec((field_ref!(this, pathname_).decay()).to_last()),
            ));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let mut c: i8 =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .const_cast()
                        .read();
                if ((c as i32) != (('/' as i8) as i32))
                    || ((*result.borrow()).len() <= 1)
                    || ((({
                        let __n = (*result.borrow()).len() - 2;
                        result.decay().offset((__n) as isize)
                    }
                    .read()) as i32)
                        != (('/' as i8) as i32))
                {
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(c);
                        (*__b0).push(0)
                    });
                }
            }
        }
        std_filesystem_path::constructor_5(
            __return.clone(),
            LvalueRef::bind(result.as_pointer()),
            std_filesystem_path_format_auto_format,
        );
        return;
    }
}
impl MoveAssignable for std_filesystem_path {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_filesystem_path>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                field!(this, pathname_)
                    .write(field!(other, pathname_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            };
            field!(other, pathname_).with_mut(|__b0| {
                (*__b0).clear();
                (*__b0).push(0)
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_eq_118(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ field!(a, path_).cloned() } == { field!(b, path_).cloned() })
        && ({ field!(a, position_).read() } == { field!(b, position_).read() });
}
pub fn operator_ne_119(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ operator_eq_118(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std_filesystem_path_iterator {
    #[offset(0)]
    #[byte_size(8)]
    path_: Ptr<std_filesystem_path>,
    #[offset(8)]
    position_: usize,
    #[offset(16)]
    #[byte_size(32)]
    element_: std_filesystem_path,
}
impl std_filesystem_path_iterator {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, path_).write(Ptr::<std_filesystem_path>::null());
        field!(this, position_).write(0_usize);
        std_filesystem_path::constructor_1(field_ptr!(this, element_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, element_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<std_filesystem_path>, mut position: usize) {
        field!(this, path_).write((p).clone());
        field!(this, position_).write(position);
        std_filesystem_path::constructor_1(field_ptr!(this, element_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, element_)));
            }
        });
        {
            std_filesystem_path_iterator::load(LvalueRef::bind(this.clone()))
        };
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, element_));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std_filesystem_path> {
        let this = this.const_cast();
        return field_ptr!(this, element_);
    }
    pub fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = this.as_pointer();
        let s: Ptr<Vec<i8>> =
            ({ std_filesystem_path::native(LvalueRef::bind(field!(this, path_).cloned())) })
                .const_cast();
        let mut size: usize = (*s.upgrade().deref()).len() - 1;
        if (field!(this, position_).read() < size)
            && (((index!(s, field!(this, position_).read()).read()) as i32) != (('/' as i8) as i32))
        {
            field!(this, position_).write({
                (*s.upgrade().deref()).find_chars(&['/' as i8], field!(this, position_).read())
            });
            if field!(this, position_).read() == usize::MAX {
                field!(this, position_).write((size).wrapping_add(1_usize));
            } else {
                {
                    std_filesystem_path_iterator::skip_separators(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((s).clone()),
                    )
                };
            }
        } else if field!(this, position_).read() < size {
            {
                std_filesystem_path_iterator::skip_separators(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((s).clone()),
                )
            };
            if field!(this, position_).read() == size {
                field!(this, position_).write((size).wrapping_add(1_usize));
            }
        } else {
            field!(this, position_).write((size).wrapping_add(1_usize));
        }
        ({ std_filesystem_path_iterator::load(LvalueRef::bind(this.clone())) });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_6(
        this: LvalueRef<Self>,
        __return: Ptr<std_filesystem_path_iterator>,
        mut _a0: i32,
    ) {
        let this = this.as_pointer();
        let old: Ptr<std_filesystem_path_iterator> = __return.clone();
        __return.write((*this.upgrade().deref()).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind((this).clone()));
        _returned_old.release();
        return;
    }
    pub fn operator_dec_7(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = this.as_pointer();
        let s: Ptr<Vec<i8>> =
            ({ std_filesystem_path::native(LvalueRef::bind(field!(this, path_).cloned())) })
                .const_cast();
        let mut end: usize = field!(this, position_).read();
        if ({ end } > { (*s.upgrade().deref()).len() - 1 }) {
            end = (*s.upgrade().deref()).len() - 1;
            if (((index!(s, (end).wrapping_sub(1_usize)).read()) as i32) == (('/' as i8) as i32))
                && ({
                    std_filesystem_path::has_relative_path(LvalueRef::bind(
                        field!(this, path_).cloned(),
                    ))
                })
            {
                field!(this, position_).write(end);
                {
                    std_filesystem_path_iterator::load(LvalueRef::bind(this.clone()))
                };
                return LvalueRef::bind((this).clone());
            }
        }
        'loop_: while (end > 0_usize)
            && (((index!(s, (end).wrapping_sub(1_usize)).read()) as i32) == (('/' as i8) as i32))
        {
            end.prefix_dec();
        }
        'loop_: while (end > 0_usize)
            && (((index!(s, (end).wrapping_sub(1_usize)).read()) as i32) != (('/' as i8) as i32))
        {
            end.prefix_dec();
        }
        field!(this, position_).write(end);
        {
            std_filesystem_path_iterator::load(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_dec_8(
        this: LvalueRef<Self>,
        __return: Ptr<std_filesystem_path_iterator>,
        mut _a0: i32,
    ) {
        let this = this.as_pointer();
        let old: Ptr<std_filesystem_path_iterator> = __return.clone();
        __return.write((*this.upgrade().deref()).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_filesystem_path_iterator::operator_dec_7(LvalueRef::bind((this).clone()));
        _returned_old.release();
        return;
    }
    fn skip_separators(this: LvalueRef<Self>, s: LvalueRef<Const<Vec<i8>>>) {
        let this = this.as_pointer();
        let s = s.const_cast();
        'loop_: while ({ field!(this, position_).read() } < { (*s.upgrade().deref()).len() - 1 })
            && (((index!(s, field!(this, position_).read()).read()) as i32) == (('/' as i8) as i32))
        {
            field!(this, position_).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    fn load(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let s: Ptr<Vec<i8>> =
            ({ std_filesystem_path::native(LvalueRef::bind(field!(this, path_).cloned())) })
                .const_cast();
        if { field!(this, position_).read() } >= { (*s.upgrade().deref()).len() - 1 } {
            {
                std_filesystem_path::clear(LvalueRef::bind(field_ptr!(this, element_)))
            };
        } else if ((index!(s, field!(this, position_).read()).read()) as i32)
            == (('/' as i8) as i32)
        {
            std_filesystem_path::operator_assign_25(
                LvalueRef::bind(field_ptr!(this, element_)),
                Ptr::<i8>::from_string_literal(b"/"),
            );
        } else {
            let mut end: usize =
                (*s.upgrade().deref()).find_chars(&['/' as i8], field!(this, position_).read());
            if end == usize::MAX {
                end = (*s.upgrade().deref()).len() - 1;
            }
            {
                temporary!(__tmp_113: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_113, {
                        throwing_basic_string_substr_117(
                            __tmp_113.as_pointer(),
                            LvalueRef::bind((s).clone()),
                            field!(this, position_).read(),
                            (end).wrapping_sub(field!(this, position_).read()),
                        )
                    });
                    std_filesystem_path::operator_assign_23(
                        LvalueRef::bind(field_ptr!(this, element_)),
                        RvalueRef::bind(__tmp_113.as_pointer()),
                    )
                }
            };
        }
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_filesystem_path_iterator>) {
        let _a0 = _a0.as_pointer();
        field!(this, path_).write({ (*_a0.upgrade().deref()).path_.clone() });
        field!(this, position_).write({ (*_a0.upgrade().deref()).position_ });
        std_filesystem_path::constructor_3(
            field_ptr!(this, element_),
            RvalueRef::bind(field_ptr!(_a0, element_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, element_)));
            }
        });
    }
}
impl IteratorTraits for std_filesystem_path_iterator {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = Ptr<std_filesystem_path>;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std_filesystem_path {
    pub fn begin(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path_iterator>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        std_filesystem_path_iterator::constructor_2(
            __return.clone(),
            (this).clone(),
            if { std_filesystem_path::empty(LvalueRef::bind(this.clone())) } {
                1
            } else {
                0
            } as usize,
        );
        return;
    }
}
impl std_filesystem_path {
    pub fn end(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path_iterator>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        std_filesystem_path_iterator::constructor_2(__return.clone(), (this).clone(), {
            (((*this.upgrade().deref()).pathname_).len() - 1).wrapping_add(1_usize)
        });
        return;
    }
}
impl std_filesystem_path {
    pub fn compare_61(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let p = p.const_cast();
        if { ({ std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) }) as i32 }
            != {
                ({ std_filesystem_path::has_root_directory(LvalueRef::bind((p).clone())) }) as i32
            }
        {
            return if { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) } {
                1
            } else {
                -1_i32
            };
        }
        object!(a, std_filesystem_path_iterator, |a| ({
            std_filesystem_path::begin(LvalueRef::bind(this.clone()), a.clone())
        }));
        object!(b, std_filesystem_path_iterator, |b| ({
            std_filesystem_path::begin(LvalueRef::bind((p).clone()), b.clone())
        }));
        object!(a_end, std_filesystem_path_iterator, |a_end| ({
            std_filesystem_path::end(LvalueRef::bind(this.clone()), a_end.clone())
        }));
        object!(b_end, std_filesystem_path_iterator, |b_end| ({
            std_filesystem_path::end(LvalueRef::bind((p).clone()), b_end.clone())
        }));
        'loop_: while ({
            operator_ne_119(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a_end.as_pointer()),
            )
        }) && ({
            operator_ne_119(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(b_end.as_pointer()),
            )
        }) {
            let mut order: i32 = (*({
                std_filesystem_path::native(LvalueRef::bind({
                    std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(a.as_pointer()))
                }))
            })
            .const_cast()
            .upgrade()
            .deref())
            .compare_chars(
                (*({
                    std_filesystem_path::native(LvalueRef::bind({
                        std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    }))
                })
                .const_cast()
                .upgrade()
                .deref())
                .chars(),
            ) as i32;
            if order != 0 {
                return order;
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(a.as_pointer()));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(b.as_pointer()));
        }
        return if {
            operator_ne_119(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a_end.as_pointer()),
            )
        } {
            1
        } else {
            if {
                operator_ne_119(
                    LvalueRef::bind(b.as_pointer()),
                    LvalueRef::bind(b_end.as_pointer()),
                )
            } {
                -1_i32
            } else {
                0
            }
        };
    }
}
impl std_filesystem_path {
    pub fn lexically_normal(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        if { std_filesystem_path::empty(LvalueRef::bind(this.clone())) } {
            std_filesystem_path::constructor_1(__return.clone());
            return;
        }
        let mut absolute: bool =
            { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) };
        object!(mut names, CxxVector<Vec<i8>>, |names| CxxVector::construct(
            names,
            ()
        ));
        let mut is_directory: bool = false;
        {
            object!(it, std_filesystem_path_iterator, |it| ({
                std_filesystem_path::begin(LvalueRef::bind(this.clone()), it.clone())
            }));
            'loop_: while {
                temporary!(__tmp_114: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_114, {
                        std_filesystem_path::end(
                            LvalueRef::bind(this.clone()),
                            __tmp_114.as_pointer(),
                        )
                    });
                    operator_ne_119(
                        LvalueRef::bind(it.as_pointer()),
                        LvalueRef::bind(__tmp_114.as_pointer()),
                    )
                }
            } {
                'for_body: {
                    let name: Ptr<Vec<i8>> = ({
                        std_filesystem_path::native(LvalueRef::bind({
                            std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                                it.as_pointer(),
                            ))
                        }))
                    })
                    .const_cast();
                    if (Ptr::<i8>::from_string_literal(b"/")).with_c_str(|__s| {
                        (*name.upgrade().deref())
                            [..(*name.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }) {
                        break 'for_body;
                    }
                    if ((*name.upgrade().deref()).len() <= 1)
                        || ((Ptr::<i8>::from_string_literal(b".")).with_c_str(|__s| {
                            (*name.upgrade().deref())
                                [..(*name.upgrade().deref()).len().saturating_sub(1)]
                                == *__s
                        }))
                    {
                        is_directory = true;
                    } else if !((Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                        (*name.upgrade().deref())
                            [..(*name.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })) {
                        CxxVector::push_back(&mut names, ((name).clone()).bind_lvalue_const());
                        is_directory = false;
                    } else if (!((names).empty()))
                        && (!(match ((names).back(),) {
                            (__tmp_115,) => {
                                (Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                                    (*__tmp_115.upgrade().deref())
                                        [..(*__tmp_115.upgrade().deref()).len().saturating_sub(1)]
                                        == *__s
                                })
                            }
                        }))
                    {
                        CxxVector::pop_back(&mut names);
                        is_directory = true;
                    } else if !(absolute) {
                        CxxVector::push_back(&mut names, ((name).clone()).bind_lvalue_const());
                        is_directory = false;
                    }
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(it.as_pointer()));
            }
        }
        let result: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (if absolute {
                Ptr::<i8>::from_string_literal(b"/")
            } else {
                Ptr::<i8>::from_string_literal(b"")
            })
            .to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (names).size() {
                'for_body: {
                    if i > 0_usize {
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push('/' as i8);
                            (*__b0).push(0)
                        });
                    }
                    {
                        let mut __tmp_116 = { (*(names).element(i).upgrade().deref()).clone() };
                        (*result.borrow_mut()).append_chars((__tmp_116).chars());
                    };
                }
                i.prefix_inc();
            }
        }
        if (is_directory)
            && (!((names).empty()))
            && (!(match ((names).back(),) {
                (__tmp_117,) => (Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                    (*__tmp_117.upgrade().deref())
                        [..(*__tmp_117.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }))
        {
            result.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push('/' as i8);
                (*__b0).push(0)
            });
        }
        if (*result.borrow()).len() <= 1 {
            std_filesystem_path::constructor_7(
                __return.clone(),
                Ptr::<i8>::from_string_literal(b"."),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_5(
                __return.clone(),
                LvalueRef::bind(result.as_pointer()),
                std_filesystem_path_format_auto_format,
            );
        };
        return;
    }
}
impl std_filesystem_path {
    pub fn lexically_relative(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_filesystem_path>,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.const_cast();
        let base = base.const_cast();
        if { ({ std_filesystem_path::is_absolute(LvalueRef::bind(this.clone())) }) as i32 } != {
            ({ std_filesystem_path::is_absolute(LvalueRef::bind((base).clone())) }) as i32
        } {
            std_filesystem_path::constructor_1(__return.clone());
            return;
        }
        object!(a, std_filesystem_path_iterator, |a| ({
            std_filesystem_path::begin(LvalueRef::bind(this.clone()), a.clone())
        }));
        object!(b, std_filesystem_path_iterator, |b| ({
            std_filesystem_path::begin(LvalueRef::bind((base).clone()), b.clone())
        }));
        object!(a_end, std_filesystem_path_iterator, |a_end| ({
            std_filesystem_path::end(LvalueRef::bind(this.clone()), a_end.clone())
        }));
        object!(b_end, std_filesystem_path_iterator, |b_end| ({
            std_filesystem_path::end(LvalueRef::bind((base).clone()), b_end.clone())
        }));
        'loop_: while ({
            operator_ne_119(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a_end.as_pointer()),
            )
        }) && ({
            operator_ne_119(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(b_end.as_pointer()),
            )
        }) && ({
            operator_eq_109(
                LvalueRef::bind(
                    ({
                        std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                            a.as_pointer(),
                        ))
                    })
                    .const_cast(),
                ),
                LvalueRef::bind(
                    ({
                        std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    })
                    .const_cast(),
                ),
            )
        }) {
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(a.as_pointer()));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(b.as_pointer()));
        }
        if ({
            operator_eq_118(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a_end.as_pointer()),
            )
        }) && ({
            operator_eq_118(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(b_end.as_pointer()),
            )
        }) {
            std_filesystem_path::constructor_7(
                __return.clone(),
                Ptr::<i8>::from_string_literal(b"."),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let mut depth: i32 = 0;
        'loop_: while {
            operator_ne_119(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(b_end.as_pointer()),
            )
        } {
            'for_body: {
                if match (({
                    std_filesystem_path::native(LvalueRef::bind({
                        std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    }))
                })
                .const_cast(),)
                {
                    (__tmp_118,) => (Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                        (*__tmp_118.upgrade().deref())
                            [..(*__tmp_118.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }),
                } {
                    depth.prefix_dec();
                } else if (!({
                    std_filesystem_path::empty(LvalueRef::bind({
                        std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    }))
                })) && (!(match (({
                    std_filesystem_path::native(LvalueRef::bind({
                        std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    }))
                })
                .const_cast(),)
                {
                    (__tmp_119,) => (Ptr::<i8>::from_string_literal(b".")).with_c_str(|__s| {
                        (*__tmp_119.upgrade().deref())
                            [..(*__tmp_119.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }),
                })) {
                    depth.prefix_inc();
                }
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(b.as_pointer()));
        }
        if (depth == 0)
            && (({
                operator_eq_118(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(a_end.as_pointer()),
                )
            }) || ({
                std_filesystem_path::empty(LvalueRef::bind({
                    std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(a.as_pointer()))
                }))
            }))
        {
            std_filesystem_path::constructor_7(
                __return.clone(),
                Ptr::<i8>::from_string_literal(b"."),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let result: Ptr<std_filesystem_path> = __return.clone();
        std_filesystem_path::constructor_1(__return.clone());
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        if depth >= 0 {
            'loop_: while depth > 0 {
                'for_body: {
                    {
                        temporary!(__tmp_120: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_120,
                                std_filesystem_path::constructor_7(
                                    __tmp_120.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b".."),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            std_filesystem_path::operator_div_assign(
                                LvalueRef::bind((result).clone()),
                                LvalueRef::bind(__tmp_120.as_pointer()),
                            )
                        }
                    };
                }
                depth.prefix_dec();
            }
            'loop_: while {
                operator_ne_119(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(a_end.as_pointer()),
                )
            } {
                'for_body: {
                    std_filesystem_path::operator_div_assign(
                        LvalueRef::bind((result).clone()),
                        LvalueRef::bind(
                            ({
                                std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                                    a.as_pointer(),
                                ))
                            })
                            .const_cast(),
                        ),
                    );
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(a.as_pointer()));
            }
        }
        _returned_result.release();
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(96)]
pub struct std_filesystem_filesystem_error___state {
    #[offset(0)]
    #[byte_size(32)]
    pub path1: std_filesystem_path,
    #[offset(32)]
    #[byte_size(32)]
    pub path2: std_filesystem_path,
    #[offset(64)]
    #[byte_size(32)]
    pub what: Vec<i8>,
}
impl std_filesystem_filesystem_error___state {
    pub fn constructor_1(
        this: Ptr<Self>,
        p1: LvalueRef<Const<std_filesystem_path>>,
        p2: LvalueRef<Const<std_filesystem_path>>,
        text: LvalueRef<Const<Vec<i8>>>,
    ) {
        let p1 = p1.const_cast();
        let p2 = p2.const_cast();
        let text = text.const_cast();
        field!(this, path1).write((*p1.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, path1)));
            }
        });
        field!(this, path2).write((*p2.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, path2)));
            }
        });
        field!(this, what).write((*text.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, what)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_filesystem_filesystem_error___state>) {
        let _a0 = _a0.as_pointer();
        std_filesystem_path::constructor_3(
            field_ptr!(this, path1),
            RvalueRef::bind(field_ptr!(_a0, path1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, path1)));
            }
        });
        std_filesystem_path::constructor_3(
            field_ptr!(this, path2),
            RvalueRef::bind(field_ptr!(_a0, path2)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, path2)));
            }
        });
        field!(this, what).write(field!(_a0, what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, what)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(72)]
pub struct std_filesystem_filesystem_error {
    #[offset(0)]
    #[byte_size(56)]
    pub __base: std_system_error,
    #[offset(56)]
    #[byte_size(16)]
    state_: std_shared_ptr_const_std_filesystem_filesystem_error___state_,
}
impl std_filesystem_filesystem_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_filesystem_filesystem_error>(
            c"NSt10filesystem16filesystem_errorE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_filesystem_filesystem_error>(offset_of_field!(
                    std_filesystem_filesystem_error,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_filesystem_filesystem_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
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
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_filesystem_filesystem_error>(offset_of_field!(
                    std_filesystem_filesystem_error,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_filesystem_filesystem_error>(offset_of_field!(
                    std_filesystem_filesystem_error,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_filesystem_filesystem_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                    .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                    .derived_ptr::<std_filesystem_filesystem_error>(offset_of_field!(
                        std_filesystem_filesystem_error,
                        __base
                    )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_filesystem_filesystem_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| {
            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
        })))
    }
}
impl std_filesystem_filesystem_error {
    fn delete_virtual(__p: Ptr<std_filesystem_filesystem_error>) {
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_filesystem_filesystem_error {
    fn destroy_virtual(this: LvalueRef<std_filesystem_filesystem_error>) {
        let __p = this.as_pointer();
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_filesystem_filesystem_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>, mut ec: std_error_code) {
        let what = what.const_cast();
        std_system_error::constructor_2(
            field_ptr!(this, __base),
            (ec).clone(),
            LvalueRef::bind((what).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_122: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_123: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_124: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_121: Value<std_shared_ptr_std_filesystem_filesystem_error___state_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_13_1(
                field_ptr!(this, state_),
                RvalueRef::bind(temporary!(__tmp_121, {
                    temporary!(
                        __tmp_122,
                        std_filesystem_path::constructor_1(__tmp_122.as_pointer())
                    );
                    temporary!(
                        __tmp_123,
                        std_filesystem_path::constructor_1(__tmp_123.as_pointer())
                    );
                    temporary!(
                        __tmp_124 = Rc::new(RefCell::new({
                            let mut __tmp2 = {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"filesystem error: "))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            };
                            __tmp2.pop();
                            ({
                                std_runtime_error::what(LvalueRef::bind(field_ptr!(
                                    field_ptr!(this, __base),
                                    __base
                                )))
                            })
                            .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                            __tmp2.push(0);
                            __tmp2
                        }))
                    );
                    make_shared_98(
                        __tmp_121.as_pointer(),
                        RvalueRef::bind(__tmp_122.as_pointer()),
                        RvalueRef::bind(__tmp_123.as_pointer()),
                        RvalueRef::bind(__tmp_124.as_pointer()),
                    )
                })),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        what: LvalueRef<Const<Vec<i8>>>,
        p1: LvalueRef<Const<std_filesystem_path>>,
        mut ec: std_error_code,
    ) {
        let what = what.const_cast();
        let p1 = p1.const_cast();
        std_system_error::constructor_2(
            field_ptr!(this, __base),
            (ec).clone(),
            LvalueRef::bind((what).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_126: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_127: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_125: Value<std_shared_ptr_std_filesystem_filesystem_error___state_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_13_1(
                field_ptr!(this, state_),
                RvalueRef::bind(temporary!(__tmp_125, {
                    temporary!(
                        __tmp_126,
                        std_filesystem_path::constructor_1(__tmp_126.as_pointer())
                    );
                    temporary!(
                        __tmp_127 = Rc::new(RefCell::new({
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = {
                                        let mut __tmp2 = {
                                            let mut __bytes = (Ptr::<i8>::from_string_literal(
                                                b"filesystem error: ",
                                            ))
                                            .to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        };
                                        __tmp2.pop();
                                        ({
                                            std_runtime_error::what(LvalueRef::bind(field_ptr!(
                                                field_ptr!(this, __base),
                                                __base
                                            )))
                                        })
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                        __tmp2.push(0);
                                        __tmp2
                                    };
                                    __tmp2.pop();
                                    (Ptr::<i8>::from_string_literal(b" ["))
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars(
                                    (*({
                                        std_filesystem_path::native(LvalueRef::bind((p1).clone()))
                                    })
                                    .const_cast()
                                    .upgrade()
                                    .deref())
                                    .chars(),
                                );
                                __s
                            };
                            __tmp2.pop();
                            (Ptr::<i8>::from_string_literal(b"]"))
                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                            __tmp2.push(0);
                            __tmp2
                        }))
                    );
                    make_shared_99(
                        __tmp_125.as_pointer(),
                        LvalueRef::bind((p1).clone()),
                        RvalueRef::bind(__tmp_126.as_pointer()),
                        RvalueRef::bind(__tmp_127.as_pointer()),
                    )
                })),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        what: LvalueRef<Const<Vec<i8>>>,
        p1: LvalueRef<Const<std_filesystem_path>>,
        p2: LvalueRef<Const<std_filesystem_path>>,
        mut ec: std_error_code,
    ) {
        let what = what.const_cast();
        let p1 = p1.const_cast();
        let p2 = p2.const_cast();
        std_system_error::constructor_2(
            field_ptr!(this, __base),
            (ec).clone(),
            LvalueRef::bind((what).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_129: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_128: Value<std_shared_ptr_std_filesystem_filesystem_error___state_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_13_1(
                field_ptr!(this, state_),
                RvalueRef::bind(temporary!(__tmp_128, {
                    temporary!(
                        __tmp_129 = Rc::new(RefCell::new({
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = {
                                        let mut __s = {
                                            let mut __tmp2 = {
                                                let mut __tmp2 = {
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(
                                                            b"filesystem error: ",
                                                        ))
                                                        .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                };
                                                __tmp2.pop();
                                                ({
                                                    std_runtime_error::what(LvalueRef::bind(
                                                        field_ptr!(
                                                            field_ptr!(this, __base),
                                                            __base
                                                        ),
                                                    ))
                                                })
                                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                                __tmp2.push(0);
                                                __tmp2
                                            };
                                            __tmp2.pop();
                                            (Ptr::<i8>::from_string_literal(b" ["))
                                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                            __tmp2.push(0);
                                            __tmp2
                                        };
                                        __s.append_chars(
                                            (*({
                                                std_filesystem_path::native(LvalueRef::bind(
                                                    (p1).clone(),
                                                ))
                                            })
                                            .const_cast()
                                            .upgrade()
                                            .deref())
                                            .chars(),
                                        );
                                        __s
                                    };
                                    __tmp2.pop();
                                    (Ptr::<i8>::from_string_literal(b"] ["))
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars(
                                    (*({
                                        std_filesystem_path::native(LvalueRef::bind((p2).clone()))
                                    })
                                    .const_cast()
                                    .upgrade()
                                    .deref())
                                    .chars(),
                                );
                                __s
                            };
                            __tmp2.pop();
                            (Ptr::<i8>::from_string_literal(b"]"))
                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                            __tmp2.push(0);
                            __tmp2
                        }))
                    );
                    make_shared_100(
                        __tmp_128.as_pointer(),
                        LvalueRef::bind((p1).clone()),
                        LvalueRef::bind((p2).clone()),
                        RvalueRef::bind(__tmp_129.as_pointer()),
                    )
                })),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_filesystem_filesystem_error>>) {
        let _a0 = _a0.const_cast();
        std_system_error::constructor_8(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_10(
            field_ptr!(this, state_),
            LvalueRef::bind(field_ptr!(_a0, state_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
            }
        });
    }
    pub fn path1(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            {
                std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, state_)),
                )
            },
            path1
        ));
    }
    pub fn path2(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            {
                std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, state_)),
                )
            },
            path2
        ));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(
            {
                std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, state_)),
                )
            },
            what
        )
        .decay();
    }
}
impl std_filesystem_path {
    fn __cpp2rust_decode(
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        s: LvalueRef<Const<Vec<i8>>>,
    ) {
        let s = s.const_cast();
        let result: Ptr<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        > = __return.clone();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            __return.clone(),
        );
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        let mut i: usize = 0_usize;
        'loop_: while { i } < { (*s.upgrade().deref()).len() - 1 } {
            let mut first: u32 = ((index!(s, i).read()) as u8) as u32;
            let mut length: usize = if first < 128_u32 {
                1
            } else {
                if first < 194_u32 {
                    0
                } else {
                    if first < 224_u32 {
                        2
                    } else {
                        if first < 240_u32 {
                            3
                        } else {
                            if first < 245_u32 { 4 } else { 0 }
                        }
                    }
                }
            } as usize;
            let mut c: u32 = if length == 1_usize {
                first
            } else {
                first & (255_u32 >> ((length).wrapping_add(1_usize)))
            };
            let mut valid: bool = (length != 0_usize)
                && ({ (i).wrapping_add(length) } <= { (*s.upgrade().deref()).len() - 1 });
            {
                let mut j: usize = 1_usize;
                'loop_: while (valid) && (j < length) {
                    'for_body: {
                        let mut next: u32 = ((index!(s, (i).wrapping_add(j)).read()) as u8) as u32;
                        valid = (next & 192_u32) == 128_u32;
                        c = (c << 6) | (next & 63_u32);
                    }
                    j.prefix_inc();
                }
            }
            if (!(valid))
                || ((length == 3_usize)
                    && ((c < 2048_u32) || ((c >= 55296_u32) && (c < 57344_u32))))
                || ((length == 4_usize) && ((c < 65536_u32) || (c > 1114111_u32)))
            {
                {
                    temporary!(__tmp_130: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ::libcc2rs::throw(
                        {
                            let __p = Ptr::alloc(
                                <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(
                                ),
                            );
                            std_filesystem_filesystem_error::constructor_1(
                                __p.clone(),
                                LvalueRef::bind(temporary!(
                                    __tmp_130 = Rc::new(RefCell::new({
                                        let mut __bytes = (Ptr::<i8>::from_string_literal(
                                            b"Cannot convert character sequence",
                                        ))
                                        .to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    }))
                                )),
                                { make_error_code_93(std_errc_illegal_byte_sequence) },
                            );
                            __p
                        },
                        "filesystem_error",
                        [
                            ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                            ("St12system_error", |__p| {
                                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                            }),
                            ("St13runtime_error", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }))
                            }),
                            ("St9exception", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                                }))
                            }),
                        ],
                    )
                };
            }
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind((result ).clone()) ,   c as i32   , )
            });
            i = { (i).wrapping_add(length) };
        }
        _returned_result.release();
        return;
    }
}
pub type std_filesystem_file_type = i8;
pub const std_filesystem_file_type_none: std_filesystem_file_type = 0;
pub const std_filesystem_file_type_not_found: std_filesystem_file_type = -1;
pub const std_filesystem_file_type_regular: std_filesystem_file_type = 1;
pub const std_filesystem_file_type_directory: std_filesystem_file_type = 2;
pub const std_filesystem_file_type_symlink: std_filesystem_file_type = 3;
pub const std_filesystem_file_type_block: std_filesystem_file_type = 4;
pub const std_filesystem_file_type_character: std_filesystem_file_type = 5;
pub const std_filesystem_file_type_fifo: std_filesystem_file_type = 6;
pub const std_filesystem_file_type_socket: std_filesystem_file_type = 7;
pub const std_filesystem_file_type_unknown: std_filesystem_file_type = 8;
pub type std_filesystem_perms = u32;
pub const std_filesystem_perms_none: std_filesystem_perms = 0;
pub const std_filesystem_perms_owner_read: std_filesystem_perms = 256;
pub const std_filesystem_perms_owner_write: std_filesystem_perms = 128;
pub const std_filesystem_perms_owner_exec: std_filesystem_perms = 64;
pub const std_filesystem_perms_owner_all: std_filesystem_perms = 448;
pub const std_filesystem_perms_group_read: std_filesystem_perms = 32;
pub const std_filesystem_perms_group_write: std_filesystem_perms = 16;
pub const std_filesystem_perms_group_exec: std_filesystem_perms = 8;
pub const std_filesystem_perms_group_all: std_filesystem_perms = 56;
pub const std_filesystem_perms_others_read: std_filesystem_perms = 4;
pub const std_filesystem_perms_others_write: std_filesystem_perms = 2;
pub const std_filesystem_perms_others_exec: std_filesystem_perms = 1;
pub const std_filesystem_perms_others_all: std_filesystem_perms = 7;
pub const std_filesystem_perms_all: std_filesystem_perms = 511;
pub const std_filesystem_perms_set_uid: std_filesystem_perms = 2048;
pub const std_filesystem_perms_set_gid: std_filesystem_perms = 1024;
pub const std_filesystem_perms_sticky_bit: std_filesystem_perms = 512;
pub const std_filesystem_perms_mask: std_filesystem_perms = 4095;
pub const std_filesystem_perms_unknown: std_filesystem_perms = 65535;
pub fn operator_bitand_120(
    mut a: std_filesystem_perms,
    mut b: std_filesystem_perms,
) -> std_filesystem_perms {
    return ((a as u32) & (b as u32)) as std_filesystem_perms;
}
pub fn operator_bitor_121(
    mut a: std_filesystem_perms,
    mut b: std_filesystem_perms,
) -> std_filesystem_perms {
    return ((a as u32) | (b as u32)) as std_filesystem_perms;
}
pub fn operator_bitnot_122(mut a: std_filesystem_perms) -> std_filesystem_perms {
    return (!(a as u32)) as std_filesystem_perms;
}
pub fn operator_bitand_assign_123(
    a: LvalueRef<std_filesystem_perms>,
    mut b: std_filesystem_perms,
) -> LvalueRef<std_filesystem_perms> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitand_120(a.read(), b) } }, (a).clone()) {
            (__tmp_132, __tmp_131) => {
                __tmp_131.write(__tmp_132);
                __tmp_131
            }
        },
    );
}
pub fn operator_bitor_assign_124(
    a: LvalueRef<std_filesystem_perms>,
    mut b: std_filesystem_perms,
) -> LvalueRef<std_filesystem_perms> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitor_121(a.read(), b) } }, (a).clone()) {
            (__tmp_134, __tmp_133) => {
                __tmp_133.write(__tmp_134);
                __tmp_133
            }
        },
    );
}
pub type std_filesystem_perm_options = u32;
pub const std_filesystem_perm_options_replace: std_filesystem_perm_options = 1;
pub const std_filesystem_perm_options_add: std_filesystem_perm_options = 2;
pub const std_filesystem_perm_options_remove: std_filesystem_perm_options = 4;
pub const std_filesystem_perm_options_nofollow: std_filesystem_perm_options = 8;
pub fn operator_bitand_125(
    mut a: std_filesystem_perm_options,
    mut b: std_filesystem_perm_options,
) -> std_filesystem_perm_options {
    return ((a as u32) & (b as u32)) as std_filesystem_perm_options;
}
pub type std_filesystem_copy_options = u16;
pub const std_filesystem_copy_options_none: std_filesystem_copy_options = 0;
pub const std_filesystem_copy_options_skip_existing: std_filesystem_copy_options = 1;
pub const std_filesystem_copy_options_overwrite_existing: std_filesystem_copy_options = 2;
pub const std_filesystem_copy_options_update_existing: std_filesystem_copy_options = 4;
pub const std_filesystem_copy_options_recursive: std_filesystem_copy_options = 8;
pub const std_filesystem_copy_options_copy_symlinks: std_filesystem_copy_options = 16;
pub const std_filesystem_copy_options_skip_symlinks: std_filesystem_copy_options = 32;
pub const std_filesystem_copy_options_directories_only: std_filesystem_copy_options = 64;
pub const std_filesystem_copy_options_create_symlinks: std_filesystem_copy_options = 128;
pub const std_filesystem_copy_options_create_hard_links: std_filesystem_copy_options = 256;
pub fn operator_bitand_126(
    mut a: std_filesystem_copy_options,
    mut b: std_filesystem_copy_options,
) -> std_filesystem_copy_options {
    return (((a as u16) as i32) & ((b as u16) as i32)) as std_filesystem_copy_options;
}
pub fn operator_bitor_127(
    mut a: std_filesystem_copy_options,
    mut b: std_filesystem_copy_options,
) -> std_filesystem_copy_options {
    return (((a as u16) as i32) | ((b as u16) as i32)) as std_filesystem_copy_options;
}
pub type std_filesystem_directory_options = u8;
pub const std_filesystem_directory_options_none: std_filesystem_directory_options = 0;
pub const std_filesystem_directory_options_follow_directory_symlink:
    std_filesystem_directory_options = 1;
pub const std_filesystem_directory_options_skip_permission_denied:
    std_filesystem_directory_options = 2;
pub fn operator_bitand_128(
    mut a: std_filesystem_directory_options,
    mut b: std_filesystem_directory_options,
) -> std_filesystem_directory_options {
    return (((a as u8) as i32) & ((b as u8) as i32)) as std_filesystem_directory_options;
}
pub fn operator_eq_129(
    _a0: LvalueRef<Const<std_filesystem_space_info>>,
    _a1: LvalueRef<Const<std_filesystem_space_info>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return ({ field!(_a0, capacity).read() } == { field!(_a1, capacity).read() })
        && (({ field!(_a0, free).read() } == { field!(_a1, free).read() })
            && ({ field!(_a0, available).read() } == { field!(_a1, available).read() }));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct std_filesystem_space_info {
    #[offset(0)]
    pub capacity: u64,
    #[offset(8)]
    pub free: u64,
    #[offset(16)]
    pub available: u64,
}
pub fn operator_eq_130(
    a: LvalueRef<Const<std_filesystem_file_status>>,
    b: LvalueRef<Const<std_filesystem_file_status>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ field!(a, type__).read() } == { field!(b, type__).read() })
        && ({ field!(a, perms_).read() } == { field!(b, perms_).read() });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_filesystem_file_status {
    #[offset(0)]
    #[byte_size(1)]
    type__: std_filesystem_file_type,
    #[offset(4)]
    #[byte_size(4)]
    perms_: std_filesystem_perms,
}
impl std_filesystem_file_status {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut type_: std_filesystem_file_type,
        mut p: std_filesystem_perms,
    ) {
        field!(this, type__).write(type_);
        field!(this, perms_).write(p);
    }
    pub fn type_3(this: LvalueRef<Const<Self>>) -> std_filesystem_file_type {
        let this = this.const_cast();
        return field!(this, type__).read();
    }
    pub fn permissions_4(this: LvalueRef<Const<Self>>) -> std_filesystem_perms {
        let this = this.const_cast();
        return field!(this, perms_).read();
    }
    pub fn type_5(this: LvalueRef<Self>, mut type_: std_filesystem_file_type) {
        let this = this.as_pointer();
        field!(this, type__).write(type_);
    }
    pub fn permissions_6(this: LvalueRef<Self>, mut p: std_filesystem_perms) {
        let this = this.as_pointer();
        field!(this, perms_).write(p);
    }
}
impl Default for std_filesystem_file_status {
    fn default() -> Self {
        {
            std_filesystem_file_status {
                type__: std_filesystem_file_type_none,
                perms_: std_filesystem_perms_unknown,
            }
        }
    }
}
pub fn status_known_131(s: std_filesystem_file_status) -> bool {
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new(s));
    return ({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
        != std_filesystem_file_type_none;
}
pub fn exists_132(s: std_filesystem_file_status) -> bool {
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new(s));
    return ({ status_known_131({ *s.borrow() }) })
        && (({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
            != std_filesystem_file_type_not_found);
}
pub fn is_character_file_133(s: std_filesystem_file_status) -> bool {
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new(s));
    return ({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
        == std_filesystem_file_type_character;
}
pub fn is_directory_134(s: std_filesystem_file_status) -> bool {
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new(s));
    return ({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
        == std_filesystem_file_type_directory;
}
pub fn is_regular_file_135(s: std_filesystem_file_status) -> bool {
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new(s));
    return ({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
        == std_filesystem_file_type_regular;
}
pub fn is_symlink_136(s: std_filesystem_file_status) -> bool {
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new(s));
    return ({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
        == std_filesystem_file_type_symlink;
}
pub fn is_other_137(mut s: std_filesystem_file_status) -> bool {
    return ({ exists_132(s) })
        && (!({ is_regular_file_135(s) }))
        && (!({ is_directory_134(s) }))
        && (!({ is_symlink_136(s) }));
}
pub fn __cpp2rust_set_errno_138(ec: LvalueRef<std_error_code>) {
    let ec = ec.as_pointer();
    {
        std_error_code::assign(
            LvalueRef::bind((ec).clone()),
            libcc2rs::cpp2rust_errno().read(),
            LvalueRef::bind(({ generic_category_91() }).const_cast()),
        )
    };
}
pub fn __cpp2rust_set_139(ec: LvalueRef<std_error_code>, mut e: std_errc) {
    let ec = ec.as_pointer();
    {
        std_error_code::assign(
            LvalueRef::bind((ec).clone()),
            e as i32,
            LvalueRef::bind(({ generic_category_91() }).const_cast()),
        )
    };
}
pub fn __cpp2rust_is_not_found_140(ec: LvalueRef<Const<std_error_code>>) -> bool {
    let ec = ec.const_cast();
    return (({ std_error_code::value(LvalueRef::bind((ec).clone())) }) == libc::ENOENT)
        || (({ std_error_code::value(LvalueRef::bind((ec).clone())) }) == libc::ENOTDIR);
}
pub fn __cpp2rust_type_141(st: LvalueRef<Const<libcc2rs::Stat>>) -> std_filesystem_file_type {
    let st = st.const_cast();
    let mut mode: u32 = field!(st, st_mode).read();
    return if ((mode) & 61440_u32) == ((32768) as u32) {
        std_filesystem_file_type_regular
    } else {
        if ((mode) & 61440_u32) == ((16384) as u32) {
            std_filesystem_file_type_directory
        } else {
            if ((mode) & 61440_u32) == ((8192) as u32) {
                std_filesystem_file_type_character
            } else {
                if ((mode) & 61440_u32) == ((24576) as u32) {
                    std_filesystem_file_type_block
                } else {
                    if ((mode) & 61440_u32) == ((4096) as u32) {
                        std_filesystem_file_type_fifo
                    } else {
                        if ((mode) & 61440_u32) == ((40960) as u32) {
                            std_filesystem_file_type_symlink
                        } else {
                            if ((mode) & 61440_u32) == ((49152) as u32) {
                                std_filesystem_file_type_socket
                            } else {
                                std_filesystem_file_type_unknown
                            }
                        }
                    }
                }
            }
        }
    };
}
pub fn __cpp2rust_status_142(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut follow: bool,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    if (if follow {
        {
            let mut __tmp_135 = { { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) } };
            let mut __tmp_136 = { st.as_pointer() };
            match (__tmp_135).with_c_bytes(nix::sys::stat::stat) {
                Ok(__s) => {
                    (__tmp_136).with_mut(|__st| *__st = Stat::from_libc(&__s));
                    0
                }
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        }
    } else {
        libcc2rs::c_lstat(
            { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) },
            st.as_pointer(),
        )
    }) != 0
    {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
        return {
            let __v: Value<std_filesystem_file_status> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_filesystem_file_status::constructor_2(
                __v.as_pointer(),
                if { __cpp2rust_is_not_found_140(LvalueRef::bind((ec).clone())) } {
                    std_filesystem_file_type_not_found
                } else {
                    if ({ std_error_code::value(LvalueRef::bind((ec).clone())) }) == libc::EOVERFLOW
                    {
                        std_filesystem_file_type_unknown
                    } else {
                        std_filesystem_file_type_none
                    }
                },
                std_filesystem_perms_unknown,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    return {
        let __v: Value<std_filesystem_file_status> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_filesystem_file_status::constructor_2(
            __v.as_pointer(),
            { __cpp2rust_type_141(LvalueRef::bind(st.as_pointer())) },
            {
                operator_bitand_120(
                    ({ (*st.borrow()).st_mode }) as std_filesystem_perms,
                    std_filesystem_perms_mask,
                )
            },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn status_143(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.const_cast();
    let ec = ec.as_pointer();
    return {
        __cpp2rust_status_142(
            LvalueRef::bind((p).clone()),
            true,
            LvalueRef::bind((ec).clone()),
        )
    };
}
pub fn status_144(p: LvalueRef<Const<std_filesystem_path>>) -> std_filesystem_file_status {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let result: Value<std_filesystem_file_status> = Rc::new(RefCell::new({
        status_143(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    }));
    if ({ std_filesystem_file_status::type_3(LvalueRef::bind(result.as_pointer())) })
        == std_filesystem_file_type_none
    {
        {
            temporary!(__tmp_137: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_137 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"status")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return *result.borrow();
}
pub fn symlink_status_145(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.const_cast();
    let ec = ec.as_pointer();
    return {
        __cpp2rust_status_142(
            LvalueRef::bind((p).clone()),
            false,
            LvalueRef::bind((ec).clone()),
        )
    };
}
pub fn symlink_status_146(p: LvalueRef<Const<std_filesystem_path>>) -> std_filesystem_file_status {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let result: Value<std_filesystem_file_status> = Rc::new(RefCell::new({
        symlink_status_145(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    }));
    if ({ std_filesystem_file_status::type_3(LvalueRef::bind(result.as_pointer())) })
        == std_filesystem_file_type_none
    {
        {
            temporary!(__tmp_138: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_138 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"symlink_status"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return *result.borrow();
}
pub fn exists_147(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.const_cast();
    return { exists_132({ status_144(LvalueRef::bind((p).clone())) }) };
}
pub fn exists_148(p: LvalueRef<Const<std_filesystem_path>>, ec: LvalueRef<std_error_code>) -> bool {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new({
        status_143(LvalueRef::bind((p).clone()), LvalueRef::bind((ec).clone()))
    }));
    if { status_known_131({ *s.borrow() }) } {
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
        return ({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
            != std_filesystem_file_type_not_found;
    }
    return false;
}
pub fn is_character_file_149(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.const_cast();
    return { is_character_file_133({ status_144(LvalueRef::bind((p).clone())) }) };
}
pub fn is_directory_150(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.const_cast();
    return { is_directory_134({ status_144(LvalueRef::bind((p).clone())) }) };
}
pub fn is_directory_151(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    return {
        is_directory_134({
            status_143(LvalueRef::bind((p).clone()), LvalueRef::bind((ec).clone()))
        })
    };
}
pub fn is_other_152(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.const_cast();
    return { is_other_137({ status_144(LvalueRef::bind((p).clone())) }) };
}
pub fn is_regular_file_153(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.const_cast();
    return { is_regular_file_135({ status_144(LvalueRef::bind((p).clone())) }) };
}
pub fn is_symlink_154(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.const_cast();
    return { is_symlink_136({ symlink_status_146(LvalueRef::bind((p).clone())) }) };
}
pub fn file_size_155(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> u64 {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    if {
        let mut __tmp_139 = { { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) } };
        let mut __tmp_140 = { st.as_pointer() };
        match (__tmp_139).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_140).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    } != 0
    {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
        return -1_i32 as u64;
    }
    let mut type_: std_filesystem_file_type =
        { __cpp2rust_type_141(LvalueRef::bind(st.as_pointer())) };
    if type_ != std_filesystem_file_type_regular {
        {
            __cpp2rust_set_139(
                LvalueRef::bind((ec).clone()),
                if type_ == std_filesystem_file_type_directory {
                    std_errc_is_a_directory
                } else {
                    std_errc_not_supported
                },
            )
        };
        return -1_i32 as u64;
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    return { (*st.borrow()).st_size } as u64;
}
pub fn file_size_156(p: LvalueRef<Const<std_filesystem_path>>) -> u64 {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result: u64 = {
        file_size_155(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_141: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_141 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot get file size"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return result;
}
pub fn hard_link_count_157(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> u64 {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    if {
        let mut __tmp_142 = { { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) } };
        let mut __tmp_143 = { st.as_pointer() };
        match (__tmp_142).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_143).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    } != 0
    {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
        return -1_i32 as u64;
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    return { (*st.borrow()).st_nlink } as u64;
}
pub fn hard_link_count_158(p: LvalueRef<Const<std_filesystem_path>>) -> u64 {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result: u64 = {
        hard_link_count_157(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_144: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_144 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot get link count"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return result;
}pub fn last_write_time_159 ( p: LvalueRef<Const<std_filesystem_path >>, ec: LvalueRef<std_error_code >, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    if {
        let mut __tmp_145 = { { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) } };
        let mut __tmp_146 = { st.as_pointer() };
        match (__tmp_145).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_146).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    } != 0
    {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
        return {
            std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::min ( )
        };
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    let since_epoch: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(
        RefCell::new({
            temporary!(__tmp_147: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_148: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_147,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                        __tmp_147.as_pointer(),
                        LvalueRef::bind(
                            (field_ptr!(field_ptr!(st.as_pointer(), st_mtim), tv_sec))
                                .reinterpret_cast::<i64>()
                        )
                    )
                );
                temporary!(
                    __tmp_148,
                    std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                        __tmp_148.as_pointer(),
                        LvalueRef::bind(field_ptr!(field_ptr!(st.as_pointer(), st_mtim), tv_nsec))
                    )
                );
                operator_add_38(
                    LvalueRef::bind(__tmp_147.as_pointer()),
                    LvalueRef::bind(__tmp_148.as_pointer()),
                )
            }
        }),
    );
    return {
        temporary!(__tmp_151: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_150: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_149: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_149 = Rc::new(RefCell::new(  { temporary!(__tmp_150, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_150.as_pointer(), LvalueRef::bind(temporary!(__tmp_151 = Rc::new(RefCell::new(6437664000_i64 ))) )) ); operator_sub_40 ( LvalueRef ::bind ( since_epoch .as_pointer() ) , LvalueRef ::bind ( __tmp_150.as_pointer() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}pub fn last_write_time_160 ( p: LvalueRef<Const<std_filesystem_path >>, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result : std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ =   { last_write_time_159 ( LvalueRef ::bind ( (p ).clone() ) , LvalueRef ::bind ( ec .as_pointer() ) , ) }   ;
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_152: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_152 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot get file time"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return result;
}
pub fn last_write_time_161(
    p: LvalueRef<Const<std_filesystem_path>>,
    time : std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___,
    ec: LvalueRef<std_error_code>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let time : Value<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >  = Rc::new(RefCell::new(time)) ;
    let mut ns: i64 = {
        temporary!(__tmp_154: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_156: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_155: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_153: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(temporary!(
                __tmp_153 = Rc::new(RefCell::new({
                    temporary!(
                        __tmp_154 = Rc::new(RefCell::new({
                            std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(time .as_pointer() ) , )
                        }))
                    );
                    temporary!(
                        __tmp_155,
                        std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                            __tmp_155.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_156 = Rc::new(RefCell::new(6437664000_i64))
                            ))
                        )
                    );
                    operator_add_39(
                        LvalueRef::bind(__tmp_154.as_pointer()),
                        LvalueRef::bind(__tmp_155.as_pointer()),
                    )
                }))
            )))
        }
    };
    let mut seconds: i64 = ns / 1000000000_i64;
    let mut rest: i64 = ns % 1000000000_i64;
    if rest < 0_i64 {
        seconds.prefix_dec();
        rest += 1000000000_i64;
    }
    let times: Value<Box<[libcc2rs::Timespec]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| Default::default())
            .collect::<Box<[libcc2rs::Timespec]>>(),
    ));
    (*times.borrow_mut())[(0) as usize].tv_sec = 0 as ::libc::time_t;
    (*times.borrow_mut())[(0) as usize].tv_nsec = (1_i64 << 30) - 2_i64;
    (*times.borrow_mut())[(1) as usize].tv_sec = seconds as ::libc::time_t;
    (*times.borrow_mut())[(1) as usize].tv_nsec = rest;
    if libcc2rs::c_utimensat(
        -100_i32,
        { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) },
        times.decay(),
        0,
    ) != 0
    {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
    } else {
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
    }
}
pub fn last_write_time_162(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut time : std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___,
) {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    {
        last_write_time_161(
            LvalueRef::bind((p).clone()),
            time,
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_157: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_157 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot set file time"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
}
pub fn current_path_163(__return: Ptr<std_filesystem_path>, ec: LvalueRef<std_error_code>) {
    let ec = ec.as_pointer();
    let mut buffer: Ptr<i8> = libcc2rs::c_getcwd(Ptr::<i8>::null(), 0_usize);
    if (buffer).is_null() {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
        std_filesystem_path::constructor_1(__return.clone());
        return;
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    let result: Ptr<std_filesystem_path> = __return.clone();
    std_filesystem_path::constructor_7(
        __return.clone(),
        (buffer).clone(),
        std_filesystem_path_format_auto_format,
    );
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    libcc2rs::c_free((buffer).to_any());
    _returned_result.release();
    return;
}
pub fn current_path_164(__return: Ptr<std_filesystem_path>) {
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let result: Ptr<std_filesystem_path> = __return.clone();
    {
        current_path_163(__return.clone(), LvalueRef::bind(ec.as_pointer()))
    };
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_158: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_1(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_158 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot get current path"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    _returned_result.release();
    return;
}
pub fn current_path_165(p: LvalueRef<Const<std_filesystem_path>>, ec: LvalueRef<std_error_code>) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.const_cast();
    let ec = ec.as_pointer();
    if libcc2rs::c_chdir({ std_filesystem_path::c_str(LvalueRef::bind((p).clone())) }) != 0 {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
    } else {
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
    }
}
pub fn current_path_166(p: LvalueRef<Const<std_filesystem_path>>) {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    {
        current_path_165(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_159: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_1(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_159 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot set current path"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
}
pub fn absolute_167(
    __return: Ptr<std_filesystem_path>,
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    if { std_filesystem_path::empty(LvalueRef::bind((p).clone())) } {
        {
            __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_invalid_argument)
        };
        std_filesystem_path::constructor_1(__return.clone());
        return;
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    if { std_filesystem_path::is_absolute(LvalueRef::bind((p).clone())) } {
        __return.write((*p.upgrade().deref()).clone());
        return;
    }
    let result: Ptr<std_filesystem_path> = __return.clone();
    {
        current_path_163(__return.clone(), LvalueRef::bind((ec).clone()))
    };
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    std_filesystem_path::operator_div_assign(
        LvalueRef::bind((result).clone()),
        LvalueRef::bind((p).clone()),
    );
    _returned_result.release();
    return;
}
pub fn absolute_168(__return: Ptr<std_filesystem_path>, p: LvalueRef<Const<std_filesystem_path>>) {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let result: Ptr<std_filesystem_path> = __return.clone();
    {
        absolute_167(
            __return.clone(),
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_160: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_160 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot make absolute path"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    _returned_result.release();
    return;
}
pub fn canonical_169(
    __return: Ptr<std_filesystem_path>,
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let mut buffer: Ptr<i8> = match ({ std_filesystem_path::c_str(LvalueRef::bind((p).clone())) })
        .with_c_os_str(|__path| ::std::fs::canonicalize(__path))
    {
        Ok(__p) => {
            let mut __bytes = __p.into_os_string().into_encoded_bytes();
            __bytes.push(0);
            if (Ptr::<i8>::null()).is_null() {
                Ptr::alloc_array(CChar::from_byte_vec(__bytes).into_boxed_slice())
            } else {
                (Ptr::<i8>::null()).write_c_bytes(&__bytes);
                Ptr::<i8>::null()
            }
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            Ptr::null()
        }
    };
    if (buffer).is_null() {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
        std_filesystem_path::constructor_1(__return.clone());
        return;
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    let result: Ptr<std_filesystem_path> = __return.clone();
    std_filesystem_path::constructor_7(
        __return.clone(),
        (buffer).clone(),
        std_filesystem_path_format_auto_format,
    );
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    libcc2rs::c_free((buffer).to_any());
    _returned_result.release();
    return;
}
pub fn canonical_170(__return: Ptr<std_filesystem_path>, p: LvalueRef<Const<std_filesystem_path>>) {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let result: Ptr<std_filesystem_path> = __return.clone();
    {
        canonical_169(
            __return.clone(),
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_161: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_161 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot make canonical path"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    _returned_result.release();
    return;
}
pub fn weakly_canonical_171(
    __return: Ptr<std_filesystem_path>,
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let mut st: std_filesystem_file_status =
        { status_143(LvalueRef::bind((p).clone()), LvalueRef::bind((ec).clone())) };
    if { exists_132(st) } {
        {
            canonical_169(
                __return.clone(),
                LvalueRef::bind((p).clone()),
                LvalueRef::bind((ec).clone()),
            )
        };
        return;
    }
    if { status_known_131(st) } {
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
    } else {
        std_filesystem_path::constructor_1(__return.clone());
        return;
    }
    object!(result, std_filesystem_path::constructor_1());
    object!(it, std_filesystem_path_iterator, |it| ({
        std_filesystem_path::begin(LvalueRef::bind((p).clone()), it.clone())
    }));
    object!(end, std_filesystem_path_iterator, |end| ({
        std_filesystem_path::end(LvalueRef::bind((p).clone()), end.clone())
    }));
    'loop_: while {
        operator_ne_119(
            LvalueRef::bind(it.as_pointer()),
            LvalueRef::bind(end.as_pointer()),
        )
    } {
        object!(longer, std_filesystem_path, |longer| operator_div_108(
            longer.clone(),
            LvalueRef::bind(result.as_pointer()),
            LvalueRef::bind(
                ({
                    std_filesystem_path_iterator::operator_deref(LvalueRef::bind(it.as_pointer()))
                })
                .const_cast()
            ),
        ));
        st = {
            status_143(
                LvalueRef::bind(longer.as_pointer()),
                LvalueRef::bind((ec).clone()),
            )
        };
        if !({ exists_132(st) }) {
            if { status_known_131(st) } {
                {
                    std_error_code::clear(LvalueRef::bind((ec).clone()))
                };
            }
            break;
        }
        assign!(result = longer);
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(it.as_pointer()));
    }
    if (!({ std_error_code::to_bool(LvalueRef::bind((ec).clone())) }))
        && (!({ std_filesystem_path::empty(LvalueRef::bind(result.as_pointer())) }))
    {
        {
            temporary!(__tmp_162: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_162, {
                    canonical_169(
                        __tmp_162.as_pointer(),
                        LvalueRef::bind(result.as_pointer()),
                        LvalueRef::bind((ec).clone()),
                    )
                });
                assign!(result = RvalueRef(__tmp_162))
            }
        };
    }
    if { std_error_code::to_bool(LvalueRef::bind((ec).clone())) } {
        std_filesystem_path::constructor_1(__return.clone());
        return;
    }
    'loop_: while {
        operator_ne_119(
            LvalueRef::bind(it.as_pointer()),
            LvalueRef::bind(end.as_pointer()),
        )
    } {
        std_filesystem_path::operator_div_assign(
            LvalueRef::bind(result.as_pointer()),
            LvalueRef::bind(
                ({
                    std_filesystem_path_iterator::operator_deref(LvalueRef::bind(it.as_pointer()))
                })
                .const_cast(),
            ),
        );
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(it.as_pointer()));
    }
    ({
        std_filesystem_path::lexically_normal(
            LvalueRef::bind(result.as_pointer()),
            __return.clone(),
        )
    });
    return;
}
pub fn weakly_canonical_172(
    __return: Ptr<std_filesystem_path>,
    p: LvalueRef<Const<std_filesystem_path>>,
) {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let result: Ptr<std_filesystem_path> = __return.clone();
    {
        weakly_canonical_171(
            __return.clone(),
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_163: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_163 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot make canonical path"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    _returned_result.release();
    return;
}
pub fn relative_173(
    __return: Ptr<std_filesystem_path>,
    p: LvalueRef<Const<std_filesystem_path>>,
    base: LvalueRef<Const<std_filesystem_path>>,
) {
    let p = p.const_cast();
    let base = base.const_cast();
    {
        temporary!(__tmp_164: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_165: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = temporary!(__tmp_164, {
                weakly_canonical_172(__tmp_164.as_pointer(), LvalueRef::bind((p).clone()))
            });
            temporary!(__tmp_165, {
                weakly_canonical_172(__tmp_165.as_pointer(), LvalueRef::bind((base).clone()))
            });
            std_filesystem_path::lexically_relative(
                LvalueRef::bind(__object),
                __return.clone(),
                LvalueRef::bind(__tmp_165.as_pointer()),
            )
        }
    };
    return;
}
pub fn proximate_174(
    __return: Ptr<std_filesystem_path>,
    p: LvalueRef<Const<std_filesystem_path>>,
    base: LvalueRef<Const<std_filesystem_path>>,
) {
    let p = p.const_cast();
    let base = base.const_cast();
    {
        temporary!(__tmp_166: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_167: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = temporary!(__tmp_166, {
                weakly_canonical_172(__tmp_166.as_pointer(), LvalueRef::bind((p).clone()))
            });
            temporary!(__tmp_167, {
                weakly_canonical_172(__tmp_167.as_pointer(), LvalueRef::bind((base).clone()))
            });
            std_filesystem_path::lexically_proximate(
                LvalueRef::bind(__object),
                __return.clone(),
                LvalueRef::bind(__tmp_167.as_pointer()),
            )
        }
    };
    return;
}
pub fn equivalent_175(
    p1: LvalueRef<Const<std_filesystem_path>>,
    p2: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p1 = p1.const_cast();
    let p2 = p2.const_cast();
    let ec = ec.as_pointer();
    let st1: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    let st2: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    let mut found1: bool = {
        let mut __tmp_168 = { { std_filesystem_path::c_str(LvalueRef::bind((p1).clone())) } };
        let mut __tmp_169 = { st1.as_pointer() };
        match (__tmp_168).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_169).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    } == 0;
    if !(found1) {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
        if !({ __cpp2rust_is_not_found_140(LvalueRef::bind((ec).clone())) }) {
            return false;
        }
    }
    let mut found2: bool = {
        let mut __tmp_170 = { { std_filesystem_path::c_str(LvalueRef::bind((p2).clone())) } };
        let mut __tmp_171 = { st2.as_pointer() };
        match (__tmp_170).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_171).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    } == 0;
    if !(found2) {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
        if !({ __cpp2rust_is_not_found_140(LvalueRef::bind((ec).clone())) }) {
            return false;
        }
    }
    if (!(found1)) || (!(found2)) {
        {
            __cpp2rust_set_139(
                LvalueRef::bind((ec).clone()),
                std_errc_no_such_file_or_directory,
            )
        };
        return false;
    }
    if ({
        is_other_137({
            let __v: Value<std_filesystem_file_status> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_filesystem_file_status::constructor_2(
                __v.as_pointer(),
                { __cpp2rust_type_141(LvalueRef::bind(st1.as_pointer())) },
                std_filesystem_perms_unknown,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    }) && ({
        is_other_137({
            let __v: Value<std_filesystem_file_status> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_filesystem_file_status::constructor_2(
                __v.as_pointer(),
                { __cpp2rust_type_141(LvalueRef::bind(st2.as_pointer())) },
                std_filesystem_perms_unknown,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    }) {
        {
            __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_not_supported)
        };
        return false;
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    return ({ (*st1.borrow()).st_dev } == { (*st2.borrow()).st_dev })
        && ({ (*st1.borrow()).st_ino } == { (*st2.borrow()).st_ino });
}
pub fn equivalent_176(
    p1: LvalueRef<Const<std_filesystem_path>>,
    p2: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let p1 = p1.const_cast();
    let p2 = p2.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result: bool = {
        equivalent_175(
            LvalueRef::bind((p1).clone()),
            LvalueRef::bind((p2).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_172: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_3(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_172 = Rc::new(RefCell::new({
                                let mut __bytes = (Ptr::<i8>::from_string_literal(
                                    b"cannot check file equivalence",
                                ))
                                .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p1).clone()),
                        LvalueRef::bind((p2).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return result;
}
pub fn read_symlink_177(
    __return: Ptr<std_filesystem_path>,
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let buffer: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..4096).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut size: isize = libcc2rs::c_readlink(
        { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) },
        buffer.decay(),
        ::std::mem::size_of::<[i8; 4096]>(),
    );
    if size < 0_isize {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
        std_filesystem_path::constructor_1(__return.clone());
        return;
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    {
        temporary!(__tmp_173: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_filesystem_path::constructor_4(
            __return.clone(),
            RvalueRef::bind(temporary!(
                __tmp_173 = Rc::new(RefCell::new({
                    let mut __tmp_174 = { size as usize };
                    let mut __v = Vec::with_capacity((__tmp_174) + 1);
                    (buffer.decay()).with_slice(__tmp_174, |__s| __v.extend_from_slice(__s));
                    __v.push(0);
                    __v
                }))
            )),
            std_filesystem_path_format_auto_format,
        )
    };
    return;
}
pub fn read_symlink_178(
    __return: Ptr<std_filesystem_path>,
    p: LvalueRef<Const<std_filesystem_path>>,
) {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let result: Ptr<std_filesystem_path> = __return.clone();
    {
        read_symlink_177(
            __return.clone(),
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_175: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_175 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"read_symlink")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    _returned_result.release();
    return;
}
pub fn create_symlink_179(
    to: LvalueRef<Const<std_filesystem_path>>,
    new_symlink: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let to = to.const_cast();
    let new_symlink = new_symlink.const_cast();
    let ec = ec.as_pointer();
    if libcc2rs::c_symlink(
        { std_filesystem_path::c_str(LvalueRef::bind((to).clone())) },
        { std_filesystem_path::c_str(LvalueRef::bind((new_symlink).clone())) },
    ) != 0
    {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
    } else {
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
    }
}
pub fn create_symlink_180(
    to: LvalueRef<Const<std_filesystem_path>>,
    new_symlink: LvalueRef<Const<std_filesystem_path>>,
) {
    let to = to.const_cast();
    let new_symlink = new_symlink.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    {
        create_symlink_179(
            LvalueRef::bind((to).clone()),
            LvalueRef::bind((new_symlink).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_176: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_3(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_176 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot create symlink"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((to).clone()),
                        LvalueRef::bind((new_symlink).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
}
pub fn create_directory_symlink_181(
    to: LvalueRef<Const<std_filesystem_path>>,
    new_symlink: LvalueRef<Const<std_filesystem_path>>,
) {
    let to = to.const_cast();
    let new_symlink = new_symlink.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    {
        create_symlink_179(
            LvalueRef::bind((to).clone()),
            LvalueRef::bind((new_symlink).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_177: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_3(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_177 = Rc::new(RefCell::new({
                                let mut __bytes = (Ptr::<i8>::from_string_literal(
                                    b"cannot create directory symlink",
                                ))
                                .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((to).clone()),
                        LvalueRef::bind((new_symlink).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
}
pub fn create_hard_link_182(
    to: LvalueRef<Const<std_filesystem_path>>,
    new_hard_link: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let to = to.const_cast();
    let new_hard_link = new_hard_link.const_cast();
    let ec = ec.as_pointer();
    if libcc2rs::c_link(
        { std_filesystem_path::c_str(LvalueRef::bind((to).clone())) },
        { std_filesystem_path::c_str(LvalueRef::bind((new_hard_link).clone())) },
    ) != 0
    {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
    } else {
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
    }
}
pub fn create_hard_link_183(
    to: LvalueRef<Const<std_filesystem_path>>,
    new_hard_link: LvalueRef<Const<std_filesystem_path>>,
) {
    let to = to.const_cast();
    let new_hard_link = new_hard_link.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    {
        create_hard_link_182(
            LvalueRef::bind((to).clone()),
            LvalueRef::bind((new_hard_link).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_178: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_3(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_178 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot create hard link"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((to).clone()),
                        LvalueRef::bind((new_hard_link).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
}
pub fn copy_symlink_184(
    existing: LvalueRef<Const<std_filesystem_path>>,
    new_symlink: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let existing = existing.const_cast();
    let new_symlink = new_symlink.const_cast();
    let ec = ec.as_pointer();
    object!(target, std_filesystem_path, |target| ({
        read_symlink_177(
            target.clone(),
            LvalueRef::bind((existing).clone()),
            LvalueRef::bind((ec).clone()),
        )
    }));
    if !({ std_error_code::to_bool(LvalueRef::bind((ec).clone())) }) {
        {
            create_symlink_179(
                LvalueRef::bind(target.as_pointer()),
                LvalueRef::bind((new_symlink).clone()),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
}
pub fn copy_symlink_185(
    existing: LvalueRef<Const<std_filesystem_path>>,
    new_symlink: LvalueRef<Const<std_filesystem_path>>,
) {
    let existing = existing.const_cast();
    let new_symlink = new_symlink.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    {
        copy_symlink_184(
            LvalueRef::bind((existing).clone()),
            LvalueRef::bind((new_symlink).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_179: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_3(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_179 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot copy symlink"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((existing).clone()),
                        LvalueRef::bind((new_symlink).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
}
pub fn __cpp2rust_create_directory_186(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut mode: u32,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    if match ({ std_filesystem_path::c_str(LvalueRef::bind((p).clone())) }).with_c_bytes(|__path| {
        nix::unistd::mkdir(__path, nix::sys::stat::Mode::from_bits_truncate(mode))
    }) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    } == 0
    {
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
        return true;
    }
    let failure: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    {
        __cpp2rust_set_errno_138(LvalueRef::bind(failure.as_pointer()))
    };
    if (({ std_error_code::value(LvalueRef::bind(failure.as_pointer())) }) != libc::EEXIST)
        || (!({ is_directory_151(LvalueRef::bind((p).clone()), LvalueRef::bind((ec).clone())) }))
    {
        ec.write({ (*failure.borrow()).clone() });
    }
    return false;
}
pub fn create_directory_187(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.const_cast();
    let ec = ec.as_pointer();
    return {
        __cpp2rust_create_directory_186(
            LvalueRef::bind((p).clone()),
            511_u32,
            LvalueRef::bind((ec).clone()),
        )
    };
}
pub fn create_directory_188(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result: bool = {
        create_directory_187(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_180: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_180 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot create directory"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return result;
}
pub fn create_directory_189(
    p: LvalueRef<Const<std_filesystem_path>>,
    attributes: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.const_cast();
    let attributes = attributes.const_cast();
    let ec = ec.as_pointer();
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    if {
        let mut __tmp_181 =
            { { std_filesystem_path::c_str(LvalueRef::bind((attributes).clone())) } };
        let mut __tmp_182 = { st.as_pointer() };
        match (__tmp_181).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_182).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    } != 0
    {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
        return false;
    }
    if !((({ (*st.borrow()).st_mode }) & 61440_u32) == ((16384) as u32)) {
        {
            __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_not_a_directory)
        };
        return false;
    }
    return {
        __cpp2rust_create_directory_186(
            LvalueRef::bind((p).clone()),
            { (*st.borrow()).st_mode },
            LvalueRef::bind((ec).clone()),
        )
    };
}
pub fn create_directories_190(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    if { std_filesystem_path::empty(LvalueRef::bind((p).clone())) } {
        {
            __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_invalid_argument)
        };
        return false;
    }
    let mut st: std_filesystem_file_status =
        { status_143(LvalueRef::bind((p).clone()), LvalueRef::bind((ec).clone())) };
    if { is_directory_134(st) } {
        return false;
    }
    if !({ status_known_131(st) }) {
        return false;
    }
    if { exists_132(st) } {
        if !({ std_error_code::to_bool(LvalueRef::bind((ec).clone())) }) {
            {
                __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_not_a_directory)
            };
        }
        return false;
    }
    object!(mut missing, CxxVector<std_filesystem_path>, |missing| {
        CxxVector::construct(missing, ())
    });
    let parent: Value<std_filesystem_path> = Rc::new(RefCell::new((*p.upgrade().deref()).clone()));
    let _dtor_parent = DestroyGuard::new(&parent);
    if ({ std_filesystem_path::has_relative_path(LvalueRef::bind(parent.as_pointer())) })
        && (!({ std_filesystem_path::has_filename(LvalueRef::bind(parent.as_pointer())) }))
    {
        {
            temporary!(__tmp_183: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_183, {
                    std_filesystem_path::parent_path(
                        LvalueRef::bind(parent.as_pointer()),
                        __tmp_183.as_pointer(),
                    )
                });
                assign!(parent = RvalueRef(__tmp_183))
            }
        };
    }
    let mut __do_while = true;
    'loop_: while __do_while || (!({ exists_132(st) })) {
        __do_while = false;
        let name: Value<Vec<i8>> = Rc::new(RefCell::new({
            temporary!(__tmp_184: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (*({
                std_filesystem_path::native(LvalueRef::bind(temporary!(__tmp_184, {
                    std_filesystem_path::filename(
                        LvalueRef::bind(parent.as_pointer()),
                        __tmp_184.as_pointer(),
                    )
                })))
            })
            .const_cast()
            .upgrade()
            .deref())
            .clone()
        }));
        let _dtor_name = DestroyGuard::new(&name);
        if (!((Ptr::<i8>::from_string_literal(b".")).with_c_str(|__s| {
            (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] == *__s
        }))) && (!((Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
            (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] == *__s
        }))) {
            CxxVector::push_back(&mut missing, (parent.as_pointer()).bind_lvalue_const());
        }
        {
            temporary!(__tmp_185: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_185, {
                    std_filesystem_path::parent_path(
                        LvalueRef::bind(parent.as_pointer()),
                        __tmp_185.as_pointer(),
                    )
                });
                assign!(parent = RvalueRef(__tmp_185))
            }
        };
        if { std_filesystem_path::empty(LvalueRef::bind(parent.as_pointer())) } {
            break;
        }
        st = {
            status_143(
                LvalueRef::bind(parent.as_pointer()),
                LvalueRef::bind((ec).clone()),
            )
        };
        if { exists_132(st) } {
            if { std_error_code::to_bool(LvalueRef::bind((ec).clone())) } {
                return false;
            }
            if !({ is_directory_134(st) }) {
                {
                    __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_not_a_directory)
                };
                return false;
            }
        }
        if !({ status_known_131(st) }) {
            return false;
        }
    }
    let mut created: bool = false;
    'loop_: while !((missing).empty()) {
        created = {
            create_directory_187(
                LvalueRef::bind((missing).back()),
                LvalueRef::bind((ec).clone()),
            )
        };
        if { std_error_code::to_bool(LvalueRef::bind((ec).clone())) } {
            return false;
        }
        CxxVector::pop_back(&mut missing);
    }
    return created;
}
pub fn create_directories_191(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result: bool = {
        create_directories_190(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_186: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_186 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot create directories"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return result;
}
pub fn remove_192(p: LvalueRef<Const<std_filesystem_path>>, ec: LvalueRef<std_error_code>) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.const_cast();
    let ec = ec.as_pointer();
    if match ({ std_filesystem_path::c_str(LvalueRef::bind((p).clone())) }).with_c_os_str(
        |__path| ::std::fs::remove_file(__path).or_else(|_| ::std::fs::remove_dir(__path)),
    ) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            -1
        }
    } == 0
    {
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
        return true;
    }
    ({ __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone())) });
    if ({ std_error_code::value(LvalueRef::bind((ec).clone())) }) == libc::ENOENT {
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
    }
    return false;
}
pub fn remove_193(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result: bool = {
        remove_192(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_187: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_187 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot remove")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return result;
}
pub fn rename_194(
    from: LvalueRef<Const<std_filesystem_path>>,
    to: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let from = from.const_cast();
    let to = to.const_cast();
    let ec = ec.as_pointer();
    if {
        let mut __tmp_188 = { { std_filesystem_path::c_str(LvalueRef::bind((from).clone())) } };
        let mut __tmp_189 = { { std_filesystem_path::c_str(LvalueRef::bind((to).clone())) } };
        match (__tmp_188).with_c_os_str(|__from| {
            (__tmp_189).with_c_os_str(|__to| ::std::fs::rename(__from, __to))
        }) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
                -1
            }
        }
    } != 0
    {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
    } else {
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
    }
}
pub fn rename_195(
    from: LvalueRef<Const<std_filesystem_path>>,
    to: LvalueRef<Const<std_filesystem_path>>,
) {
    let from = from.const_cast();
    let to = to.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    {
        rename_194(
            LvalueRef::bind((from).clone()),
            LvalueRef::bind((to).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_190: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_3(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_190 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot rename")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((from).clone()),
                        LvalueRef::bind((to).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
}
pub fn resize_file_196(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut size: u64,
    ec: LvalueRef<std_error_code>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.const_cast();
    let ec = ec.as_pointer();
    if size > ((9223372036854775807_i64) as u64) {
        {
            __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_invalid_argument)
        };
    } else if libcc2rs::c_truncate(
        { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) },
        size as ::libc::off_t,
    ) != 0
    {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
    } else {
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
    }
}
pub fn resize_file_197(p: LvalueRef<Const<std_filesystem_path>>, mut size: u64) {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    {
        resize_file_196(
            LvalueRef::bind((p).clone()),
            size,
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_191: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_191 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot resize file"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
}
pub fn permissions_198(
    p: LvalueRef<Const<std_filesystem_path>>,
    prms: std_filesystem_perms,
    mut options: std_filesystem_perm_options,
    ec: LvalueRef<std_error_code>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let prms: Value<std_filesystem_perms> = Rc::new(RefCell::new(prms));
    let mut replace: bool = ({ operator_bitand_125(options, std_filesystem_perm_options_replace) })
        != <std_filesystem_perm_options>::default();
    let mut add: bool = ({ operator_bitand_125(options, std_filesystem_perm_options_add) })
        != <std_filesystem_perm_options>::default();
    let mut remove: bool = ({ operator_bitand_125(options, std_filesystem_perm_options_remove) })
        != <std_filesystem_perm_options>::default();
    let mut nofollow: bool =
        ({ operator_bitand_125(options, std_filesystem_perm_options_nofollow) })
            != <std_filesystem_perm_options>::default();
    if (((replace as i32) + (add as i32)) + (remove as i32)) != 1 {
        {
            __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_invalid_argument)
        };
        return;
    }
    operator_bitand_assign_123(
        LvalueRef::bind(prms.as_pointer()),
        std_filesystem_perms_mask,
    );
    if (add) || (remove) || (nofollow) {
        let st: Value<std_filesystem_file_status> = Rc::new(RefCell::new(if nofollow {
            { symlink_status_145(LvalueRef::bind((p).clone()), LvalueRef::bind((ec).clone())) }
        } else {
            { status_143(LvalueRef::bind((p).clone()), LvalueRef::bind((ec).clone())) }
        }));
        if { std_error_code::to_bool(LvalueRef::bind((ec).clone())) } {
            return;
        }
        if (nofollow) && ({ is_symlink_136({ *st.borrow() }) }) {
            {
                __cpp2rust_set_139(
                    LvalueRef::bind((ec).clone()),
                    std_errc_operation_not_supported,
                )
            };
            return;
        }
        if add {
            operator_bitor_assign_124(LvalueRef::bind(prms.as_pointer()), {
                std_filesystem_file_status::permissions_4(LvalueRef::bind(st.as_pointer()))
            });
        } else if remove {
            let __rhs = {
                operator_bitand_120(
                    { std_filesystem_file_status::permissions_4(LvalueRef::bind(st.as_pointer())) },
                    { operator_bitnot_122({ *prms.borrow() }) },
                )
            };
            (*prms.borrow_mut()) = __rhs;
        }
    }
    if libcc2rs::c_chmod(
        { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) },
        { (*prms.borrow()) as u32 },
    ) != 0
    {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
    } else {
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
    }
}
pub fn permissions_199(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut prms: std_filesystem_perms,
    mut options: std_filesystem_perm_options,
) {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    {
        permissions_198(
            LvalueRef::bind((p).clone()),
            prms,
            options,
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_192: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_192 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot set permissions"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
}
pub fn space_200(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_space_info {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let mut info: std_filesystem_space_info = <std_filesystem_space_info>::default();
    info.capacity = -1_i32 as u64;
    info.free = -1_i32 as u64;
    info.available = -1_i32 as u64;
    let st: Value<libcc2rs::Statvfs> = Rc::new(RefCell::new(Default::default()));
    if libcc2rs::c_statvfs(
        { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) },
        st.as_pointer(),
    ) != 0
    {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
        return info;
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    let mut size: u64 = if { (*st.borrow()).f_frsize } != 0_u64 {
        { (*st.borrow()).f_frsize }
    } else {
        { (*st.borrow()).f_bsize }
    };
    info.capacity = ({ (*st.borrow()).f_blocks }).wrapping_mul(size);
    info.free = ({ (*st.borrow()).f_bfree }).wrapping_mul(size);
    info.available = ({ (*st.borrow()).f_bavail }).wrapping_mul(size);
    return info;
}
pub fn space_201(p: LvalueRef<Const<std_filesystem_path>>) -> std_filesystem_space_info {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result: std_filesystem_space_info = {
        space_200(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_193: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_193 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot get free space"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return result;
}
pub fn __cpp2rust_temp_directory_path_202(
    __return: Ptr<std_filesystem_path>,
    ec: LvalueRef<std_error_code>,
) {
    let ec = ec.as_pointer();
    let mut directory: Ptr<i8> = {
        use ::std::os::unix::ffi::OsStrExt;
        match (Ptr::<i8>::from_string_literal(b"TMPDIR"))
            .with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name)))
        {
            Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
            None => Ptr::null(),
        }
    };
    if (directory).is_null() {
        directory = {
            use ::std::os::unix::ffi::OsStrExt;
            match (Ptr::<i8>::from_string_literal(b"TMP"))
                .with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name)))
            {
                Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
                None => Ptr::null(),
            }
        };
    }
    if (directory).is_null() {
        directory = {
            use ::std::os::unix::ffi::OsStrExt;
            match (Ptr::<i8>::from_string_literal(b"TEMP"))
                .with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name)))
            {
                Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
                None => Ptr::null(),
            }
        };
    }
    if (directory).is_null() {
        directory = {
            use ::std::os::unix::ffi::OsStrExt;
            match (Ptr::<i8>::from_string_literal(b"TEMPDIR"))
                .with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name)))
            {
                Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
                None => Ptr::null(),
            }
        };
    }
    let result: Ptr<std_filesystem_path> = __return.clone();
    std_filesystem_path::constructor_7(
        __return.clone(),
        if !((directory).is_null()) {
            (directory).clone()
        } else {
            Ptr::<i8>::from_string_literal(b"/tmp")
        },
        std_filesystem_path_format_auto_format,
    );
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    let mut st: std_filesystem_file_status = {
        status_143(
            LvalueRef::bind((result).clone()),
            LvalueRef::bind((ec).clone()),
        )
    };
    if (!({ std_error_code::to_bool(LvalueRef::bind((ec).clone())) }))
        && (!({ is_directory_134(st) }))
    {
        {
            __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_not_a_directory)
        };
    }
    _returned_result.release();
    return;
}
pub fn temp_directory_path_203(__return: Ptr<std_filesystem_path>) {
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let result: Ptr<std_filesystem_path> = __return.clone();
    {
        __cpp2rust_temp_directory_path_202(__return.clone(), LvalueRef::bind(ec.as_pointer()))
    };
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_194: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_194 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"temp_directory_path"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((result).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    _returned_result.release();
    return;
}
pub fn operator_shl_204(
    os: LvalueRef<Stream>,
    entry: LvalueRef<Const<std_filesystem_directory_entry>>,
) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    let entry = entry.const_cast();
    return LvalueRef::bind(
        ({
            operator_shl_111(
                LvalueRef::bind((os).clone()),
                LvalueRef::bind(field_ptr!(entry, path_)),
            )
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_filesystem_directory_entry {
    #[offset(0)]
    #[byte_size(32)]
    path_: std_filesystem_path,
    #[offset(32)]
    #[byte_size(1)]
    type__: std_filesystem_file_type,
}
impl std_filesystem_directory_entry {
    pub fn constructor_1(this: Ptr<Self>) {
        std_filesystem_path::constructor_1(field_ptr!(this, path_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, path_)));
            }
        });
        field!(this, type__).write(std_filesystem_file_type_none);
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_filesystem_directory_entry>) {
        let other = other.as_pointer();
        std_filesystem_path::constructor_3(
            field_ptr!(this, path_),
            RvalueRef::bind(field_ptr!(other, path_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, path_)));
            }
        });
        field!(this, type__).write({ (*other.upgrade().deref()).type__ });
    }
    pub fn constructor_4(this: Ptr<Self>, p: LvalueRef<Const<std_filesystem_path>>) {
        let p = p.const_cast();
        field!(this, path_).write((*p.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, path_)));
            }
        });
        field!(this, type__).write(std_filesystem_file_type_none);
        {
            std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this.clone()))
        };
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.const_cast();
        let ec = ec.as_pointer();
        field!(this, path_).write((*p.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, path_)));
            }
        });
        field!(this, type__).write(std_filesystem_file_type_none);
        {
            std_filesystem_directory_entry::refresh_14(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        };
        if { std_error_code::to_bool(LvalueRef::bind((ec).clone())) } {
            {
                std_filesystem_path::clear(LvalueRef::bind(field_ptr!(this, path_)))
            };
        }
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut type_: std_filesystem_file_type,
    ) {
        let p = p.const_cast();
        field!(this, path_).write((*p.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, path_)));
            }
        });
        field!(this, type__).write(type_);
    }
    pub fn assign_9(this: LvalueRef<Self>, p: LvalueRef<Const<std_filesystem_path>>) {
        let this = this.as_pointer();
        let p = p.const_cast();
        assign!(*field_ptr!(this, path_) = p);
        {
            std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this.clone()))
        };
    }
    pub fn assign_10(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let this = this.as_pointer();
        let p = p.const_cast();
        let ec = ec.as_pointer();
        assign!(*field_ptr!(this, path_) = p);
        {
            std_filesystem_directory_entry::refresh_14(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn replace_filename_11(this: LvalueRef<Self>, p: LvalueRef<Const<std_filesystem_path>>) {
        let this = this.as_pointer();
        let p = p.const_cast();
        {
            std_filesystem_path::replace_filename(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((p).clone()),
            )
        };
        {
            std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this.clone()))
        };
    }
    pub fn replace_filename_12(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let this = this.as_pointer();
        let p = p.const_cast();
        let ec = ec.as_pointer();
        {
            std_filesystem_path::replace_filename(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((p).clone()),
            )
        };
        {
            std_filesystem_directory_entry::refresh_14(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn refresh_13(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_195: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = {
                std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                    __tmp_195 = Rc::new(RefCell::new({
                        symlink_status_146(LvalueRef::bind(field_ptr!(this, path_)))
                    }))
                )))
            };
            field!(this, type__).write(__rhs)
        };
    }
    pub fn refresh_14(this: LvalueRef<Self>, ec: LvalueRef<std_error_code>) {
        let this = this.as_pointer();
        let ec = ec.as_pointer();
        {
            temporary!(__tmp_196: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = {
                std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                    __tmp_196 = Rc::new(RefCell::new({
                        symlink_status_145(
                            LvalueRef::bind(field_ptr!(this, path_)),
                            LvalueRef::bind((ec).clone()),
                        )
                    }))
                )))
            };
            field!(this, type__).write(__rhs)
        };
    }
    pub fn path(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, path_));
    }
    pub fn to_pconststd_filesystem_path(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, path_));
    }
    pub fn exists_17(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            exists_132({
                std_filesystem_directory_entry::known_status_50(LvalueRef::bind(this.clone()))
            })
        };
    }
    pub fn exists_18(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            exists_132({
                std_filesystem_directory_entry::known_status_51(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((ec).clone()),
                )
            })
        };
    }
    pub fn is_block_file_19(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_48(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_block;
    }
    pub fn is_block_file_20(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_49(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_block;
    }
    pub fn is_character_file_21(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_48(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_character;
    }
    pub fn is_character_file_22(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_49(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_character;
    }
    pub fn is_directory_23(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_48(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_directory;
    }
    pub fn is_directory_24(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_49(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_directory;
    }
    pub fn is_fifo_25(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_48(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_fifo;
    }
    pub fn is_fifo_26(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_49(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_fifo;
    }
    pub fn is_other_27(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            is_other_137({
                std_filesystem_directory_entry::known_status_50(LvalueRef::bind(this.clone()))
            })
        };
    }
    pub fn is_other_28(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            is_other_137({
                std_filesystem_directory_entry::known_status_51(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((ec).clone()),
                )
            })
        };
    }
    pub fn is_regular_file_29(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_48(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_regular;
    }
    pub fn is_regular_file_30(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_49(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_regular;
    }
    pub fn is_socket_31(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_48(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_socket;
    }
    pub fn is_socket_32(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_49(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_socket;
    }
    pub fn is_symlink_33(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            temporary!(__tmp_197: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (if field!(this, type__).read() != std_filesystem_file_type_none {
                field!(this, type__).read()
            } else {
                {
                    std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                        __tmp_197 = Rc::new(RefCell::new({
                            std_filesystem_directory_entry::symlink_status_43(LvalueRef::bind(
                                this.clone(),
                            ))
                        }))
                    )))
                }
            }) == std_filesystem_file_type_symlink
        };
    }
    pub fn is_symlink_34(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
        return {
            temporary!(__tmp_198: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (if field!(this, type__).read() != std_filesystem_file_type_none {
                field!(this, type__).read()
            } else {
                {
                    std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                        __tmp_198 = Rc::new(RefCell::new({
                            std_filesystem_directory_entry::symlink_status_44(
                                LvalueRef::bind(this.clone()),
                                LvalueRef::bind((ec).clone()),
                            )
                        }))
                    )))
                }
            }) == std_filesystem_file_type_symlink
        };
    }
    pub fn file_size_35(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        return { file_size_156(LvalueRef::bind(field_ptr!(this, path_))) };
    }
    pub fn file_size_36(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> u64 {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            file_size_155(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn hard_link_count_37(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        return { hard_link_count_158(LvalueRef::bind(field_ptr!(this, path_))) };
    }
    pub fn hard_link_count_38(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> u64 {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            hard_link_count_157(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((ec).clone()),
            )
        };
    }    pub fn last_write_time_39 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let this = this.const_cast();
        return { last_write_time_160(LvalueRef::bind(field_ptr!(this, path_))) };
    }    pub fn last_write_time_40 ( this: LvalueRef<Const<Self>> , ec: LvalueRef<std_error_code >, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            last_write_time_159(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn status_41(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.const_cast();
        return { status_144(LvalueRef::bind(field_ptr!(this, path_))) };
    }
    pub fn status_42(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            status_143(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn symlink_status_43(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.const_cast();
        return { symlink_status_146(LvalueRef::bind(field_ptr!(this, path_))) };
    }
    pub fn symlink_status_44(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            symlink_status_145(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            operator_eq_109(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind(field_ptr!(other, path_)),
            )
        };
    }
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            operator_cmp_110(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind(field_ptr!(other, path_)),
            )
        };
    }
    fn has_type(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(this, type__).read() != std_filesystem_file_type_none)
            && (field!(this, type__).read() != std_filesystem_file_type_symlink);
    }
    fn type_48(this: LvalueRef<Const<Self>>) -> std_filesystem_file_type {
        let this = this.const_cast();
        return {
            temporary!(__tmp_199: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if { std_filesystem_directory_entry::has_type(LvalueRef::bind(this.clone())) } {
                field!(this, type__).read()
            } else {
                {
                    std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                        __tmp_199 = Rc::new(RefCell::new({
                            std_filesystem_directory_entry::status_41(LvalueRef::bind(this.clone()))
                        }))
                    )))
                }
            }
        };
    }
    fn type_49(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_type {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        if { std_filesystem_directory_entry::has_type(LvalueRef::bind(this.clone())) } {
            {
                std_error_code::clear(LvalueRef::bind((ec).clone()))
            };
            return field!(this, type__).read();
        }
        return {
            temporary!(__tmp_200: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                    __tmp_200 = Rc::new(RefCell::new({
                        std_filesystem_directory_entry::status_42(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind((ec).clone()),
                        )
                    }))
                )))
            }
        };
    }
    fn known_status_50(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.const_cast();
        return {
            let __v: Value<std_filesystem_file_status> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_filesystem_file_status::constructor_2(
                __v.as_pointer(),
                { std_filesystem_directory_entry::type_48(LvalueRef::bind(this.clone())) },
                std_filesystem_perms_unknown,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn known_status_51(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            let __v: Value<std_filesystem_file_status> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_filesystem_file_status::constructor_2(
                __v.as_pointer(),
                {
                    std_filesystem_directory_entry::type_49(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((ec).clone()),
                    )
                },
                std_filesystem_perms_unknown,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(80)]
pub struct std_filesystem___cpp2rust_directory {
    #[offset(0)]
    #[byte_size(40)]
    pub entry: std_filesystem_directory_entry,
    #[offset(40)]
    #[byte_size(32)]
    path_: std_filesystem_path,
    #[offset(72)]
    #[byte_size(8)]
    directory_: Ptr<libcc2rs::CDir>,
}
impl std_filesystem___cpp2rust_directory {
    pub fn constructor_1(
        this: Ptr<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut skip_permission_denied: bool,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.const_cast();
        let ec = ec.as_pointer();
        std_filesystem_directory_entry::constructor_1(field_ptr!(this, entry));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, entry)));
            }
        });
        field!(this, path_).write((*p.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, path_)));
            }
        });
        field!(this, directory_).write(
            match ({ std_filesystem_path::c_str(LvalueRef::bind((p).clone())) }).with_c_bytes(
                |__path| {
                    nix::dir::Dir::open(
                        __path,
                        nix::fcntl::OFlag::O_RDONLY,
                        nix::sys::stat::Mode::empty(),
                    )
                },
            ) {
                Ok(__dir) => Ptr::alloc(CDir::from_dir(__dir)),
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    Ptr::null()
                }
            },
        );
        if !((field!(this, directory_).cloned()).is_null()) {
            {
                std_error_code::clear(LvalueRef::bind((ec).clone()))
            };
            return;
        }
        ({ __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone())) });
        if (skip_permission_denied)
            && (({ std_error_code::value(LvalueRef::bind((ec).clone())) }) == libc::EACCES)
        {
            {
                std_error_code::clear(LvalueRef::bind((ec).clone()))
            };
        }
    }
    pub fn is_open(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, directory_).cloned()).is_null());
    }
    pub fn advance(this: LvalueRef<Self>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.as_pointer();
        let ec = ec.as_pointer();
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
        'loop_: while true {
            libcc2rs::cpp2rust_errno().write(0);
            let mut next: Ptr<libcc2rs::Dirent> = (field!(this, directory_).cloned()).with(|__d| {
                let __i = __d.pos.get();
                if __i >= __d.entries.len() {
                    Ptr::null()
                } else {
                    __d.pos.set(__i + 1);
                    let __e = &__d.entries[__i];
                    Ptr::alloc(Dirent::from_entry(__e.0, &__e.1, __e.2))
                }
            });
            if (next).is_null() {
                if (libcc2rs::cpp2rust_errno().read()) != 0 {
                    {
                        __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
                    };
                }
                return false;
            }
            let name: Value<Vec<i8>> = Rc::new(RefCell::new({
                let mut __bytes = (array_field_ptr!(next, d_name)).to_c_bytes();
                __bytes.push(0);
                __bytes
            }));
            let _dtor_name = DestroyGuard::new(&name);
            if (!((Ptr::<i8>::from_string_literal(b".")).with_c_str(|__s| {
                (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] == *__s
            }))) && (!((Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] == *__s
            }))) {
                {
                    temporary!(__tmp_203: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_202: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_201: Value<std_filesystem_directory_entry > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_201,
                            std_filesystem_directory_entry::constructor_6(
                                __tmp_201.as_pointer(),
                                LvalueRef::bind(temporary!(__tmp_202, {
                                    temporary!(
                                        __tmp_203,
                                        std_filesystem_path::constructor_5(
                                            __tmp_203.as_pointer(),
                                            LvalueRef::bind(name.as_pointer()),
                                            std_filesystem_path_format_auto_format
                                        )
                                    );
                                    operator_div_108(
                                        __tmp_202.as_pointer(),
                                        LvalueRef::bind(field_ptr!(this, path_)),
                                        LvalueRef::bind(__tmp_203.as_pointer()),
                                    )
                                })),
                                {
                                    std_filesystem___cpp2rust_directory::type_(
                                        field!(next, d_type).read(),
                                    )
                                }
                            )
                        );
                        assign!(*field_ptr!(this, entry) = RvalueRef(__tmp_201))
                    }
                };
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn type_(mut t: u8) -> std_filesystem_file_type {
        'switch: {
            match { t as i32 } {
                __v if __v == ((8_u32) as i32) => {
                    return std_filesystem_file_type_regular;
                }
                __v if __v == ((4_u32) as i32) => {
                    return std_filesystem_file_type_directory;
                }
                __v if __v == ((10_u32) as i32) => {
                    return std_filesystem_file_type_symlink;
                }
                __v if __v == ((6_u32) as i32) => {
                    return std_filesystem_file_type_block;
                }
                __v if __v == ((2_u32) as i32) => {
                    return std_filesystem_file_type_character;
                }
                __v if __v == ((1_u32) as i32) => {
                    return std_filesystem_file_type_fifo;
                }
                __v if __v == ((12_u32) as i32) => {
                    return std_filesystem_file_type_socket;
                }
                _ => {
                    return std_filesystem_file_type_none;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
}
impl Destructible for std_filesystem___cpp2rust_directory {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(this, directory_).cloned()).is_null()) {
            {
                (field!(this, directory_).cloned()).delete();
                0
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, path_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, entry)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_filesystem___cpp2rust_directory_entry_proxy {
    #[offset(0)]
    #[byte_size(40)]
    entry_: std_filesystem_directory_entry,
}
impl std_filesystem___cpp2rust_directory_entry_proxy {
    pub fn constructor_1(this: Ptr<Self>, entry: LvalueRef<Const<std_filesystem_directory_entry>>) {
        let entry = entry.const_cast();
        field!(this, entry_).write((*entry.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, entry_)));
            }
        });
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_directory_entry>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, entry_));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_filesystem___cpp2rust_directory_entry_proxy>,
    ) {
        let _a0 = _a0.as_pointer();
        std_filesystem_directory_entry::constructor_3(
            field_ptr!(this, entry_),
            RvalueRef::bind(field_ptr!(_a0, entry_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, entry_)));
            }
        });
    }
}
pub fn operator_eq_205(
    a: LvalueRef<Const<std_filesystem_directory_iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let a = a.const_cast();
    return {
        operator_eq_105(
            LvalueRef::bind(field_ptr!(a, directory_)),
            Ptr::<()>::null().to_any(),
        )
    };
}
pub fn operator_eq_206(
    a: LvalueRef<Const<std_filesystem_directory_iterator>>,
    b: LvalueRef<Const<std_filesystem_directory_iterator>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_eq_103(
            LvalueRef::bind(field_ptr!(a, directory_)),
            LvalueRef::bind(field_ptr!(b, directory_)),
        )
    };
}
pub fn operator_ne_207(
    a: LvalueRef<Const<std_filesystem_directory_iterator>>,
    b: LvalueRef<Const<std_filesystem_directory_iterator>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({
        operator_eq_103(
            LvalueRef::bind(field_ptr!(a, directory_)),
            LvalueRef::bind(field_ptr!(b, directory_)),
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_filesystem_directory_iterator {
    #[offset(0)]
    #[byte_size(16)]
    directory_: std_shared_ptr_std_filesystem___cpp2rust_directory_,
}
impl std_filesystem_directory_iterator {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, p: LvalueRef<Const<std_filesystem_path>>) {
        let p = p.const_cast();
        field!(this, directory_)
            .write(<std_shared_ptr_std_filesystem___cpp2rust_directory_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, directory_)));
            }
        });
        {
            std_filesystem_directory_iterator::open_12(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((p).clone()),
                std_filesystem_directory_options_none,
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut options: std_filesystem_directory_options,
    ) {
        let p = p.const_cast();
        field!(this, directory_)
            .write(<std_shared_ptr_std_filesystem___cpp2rust_directory_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, directory_)));
            }
        });
        {
            std_filesystem_directory_iterator::open_12(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((p).clone()),
                options,
            )
        };
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.const_cast();
        let ec = ec.as_pointer();
        field!(this, directory_)
            .write(<std_shared_ptr_std_filesystem___cpp2rust_directory_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, directory_)));
            }
        });
        {
            std_filesystem_directory_iterator::open_11(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((p).clone()),
                std_filesystem_directory_options_none,
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut options: std_filesystem_directory_options,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.const_cast();
        let ec = ec.as_pointer();
        field!(this, directory_)
            .write(<std_shared_ptr_std_filesystem___cpp2rust_directory_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, directory_)));
            }
        });
        {
            std_filesystem_directory_iterator::open_11(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((p).clone()),
                options,
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_directory_entry>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, directory_)),
                )
            },
            entry
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std_filesystem_directory_entry> {
        let this = this.const_cast();
        return field_ptr!(
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, directory_)),
                )
            },
            entry
        );
    }
    pub fn operator_inc_8(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_directory_iterator> {
        let this = this.as_pointer();
        let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
        if !({
            std_shared_ptr_std_filesystem___cpp2rust_directory_::to_bool(LvalueRef::bind(
                field_ptr!(this, directory_),
            ))
        }) {
            {
                __cpp2rust_set_139(LvalueRef::bind(ec.as_pointer()), std_errc_invalid_argument)
            };
            {
                temporary!(__tmp_204: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(
                            <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                        );
                        std_filesystem_filesystem_error::constructor_1(
                            __p.clone(),
                            LvalueRef::bind(temporary!(
                                __tmp_204 = Rc::new(RefCell::new({
                                    let mut __bytes = (Ptr::<i8>::from_string_literal(
                                        b"cannot advance non-dereferenceable directory iterator",
                                    ))
                                    .to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            )),
                            { (*ec.borrow()).clone() },
                        );
                        __p
                    },
                    "filesystem_error",
                    [
                        ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                        ("St12system_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St13runtime_error", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                        ("St9exception", |__p| {
                            Box::new((__p).map_non_null(|__p| {
                                field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                            }))
                        }),
                    ],
                )
            };
        }
        ({
            std_filesystem_directory_iterator::increment(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(ec.as_pointer()),
            )
        });
        if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
            {
                temporary!(__tmp_205: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(
                            <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                        );
                        std_filesystem_filesystem_error::constructor_1(
                            __p.clone(),
                            LvalueRef::bind(temporary!(
                                __tmp_205 = Rc::new(RefCell::new({
                                    let mut __bytes = (Ptr::<i8>::from_string_literal(
                                        b"directory iterator cannot advance",
                                    ))
                                    .to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            )),
                            { (*ec.borrow()).clone() },
                        );
                        __p
                    },
                    "filesystem_error",
                    [
                        ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                        ("St12system_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St13runtime_error", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                        ("St9exception", |__p| {
                            Box::new((__p).map_non_null(|__p| {
                                field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                            }))
                        }),
                    ],
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn increment(
        this: LvalueRef<Self>,
        ec: LvalueRef<std_error_code>,
    ) -> LvalueRef<std_filesystem_directory_iterator> {
        let this = this.as_pointer();
        let ec = ec.as_pointer();
        if !({
            std_shared_ptr_std_filesystem___cpp2rust_directory_::to_bool(LvalueRef::bind(
                field_ptr!(this, directory_),
            ))
        }) {
            {
                __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_invalid_argument)
            };
        } else if !({
            std_filesystem___cpp2rust_directory::advance(
                LvalueRef::bind({
                    std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                        LvalueRef::bind(field_ptr!(this, directory_)),
                    )
                }),
                LvalueRef::bind((ec).clone()),
            )
        }) {
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_::reset(LvalueRef::bind(
                    field_ptr!(this, directory_),
                ))
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_10(
        this: LvalueRef<Self>,
        __return: Ptr<std_filesystem___cpp2rust_directory_entry_proxy>,
        mut _a0: i32,
    ) {
        let this = this.as_pointer();
        let old: Ptr<std_filesystem___cpp2rust_directory_entry_proxy> = __return.clone();
        std_filesystem___cpp2rust_directory_entry_proxy::constructor_1(
            __return.clone(),
            LvalueRef::bind(
                ({
                    std_filesystem_directory_iterator::operator_deref(LvalueRef::bind(
                        (this).clone(),
                    ))
                })
                .const_cast(),
            ),
        );
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_filesystem_directory_iterator::operator_inc_8(LvalueRef::bind((this).clone()));
        _returned_old.release();
        return;
    }
    fn open_11(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut options: std_filesystem_directory_options,
        ec: LvalueRef<std_error_code>,
    ) {
        let this = this.as_pointer();
        let p = p.const_cast();
        let ec = ec.as_pointer();
        object!(
            directory,
            std_shared_ptr_std_filesystem___cpp2rust_directory_,
            |directory| {
                temporary!(__tmp_206: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_206 = Rc::new(RefCell::new(
                            ({
                                operator_bitand_128(
                                    options,
                                    std_filesystem_directory_options_skip_permission_denied,
                                )
                            }) != std_filesystem_directory_options_none
                        ))
                    );
                    make_shared_101(
                        directory.clone(),
                        LvalueRef::bind((p).clone()),
                        RvalueRef::bind(__tmp_206.as_pointer()),
                        LvalueRef::bind((ec).clone()),
                    )
                }
            }
        );
        if ({
            std_filesystem___cpp2rust_directory::is_open(LvalueRef::bind({
                std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                    LvalueRef::bind(directory.as_pointer()),
                )
            }))
        }) && ({
            std_filesystem___cpp2rust_directory::advance(
                LvalueRef::bind({
                    std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                        LvalueRef::bind(directory.as_pointer()),
                    )
                }),
                LvalueRef::bind((ec).clone()),
            )
        }) {
            assign!(*field_ptr!(this, directory_) = directory);
        }
    }
    fn open_12(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut options: std_filesystem_directory_options,
    ) {
        let this = this.as_pointer();
        let p = p.const_cast();
        let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
        {
            std_filesystem_directory_iterator::open_11(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((p).clone()),
                options,
                LvalueRef::bind(ec.as_pointer()),
            )
        };
        if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
            {
                temporary!(__tmp_207: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(
                            <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                        );
                        std_filesystem_filesystem_error::constructor_2(
                            __p.clone(),
                            LvalueRef::bind(temporary!(
                                __tmp_207 = Rc::new(RefCell::new({
                                    let mut __bytes = (Ptr::<i8>::from_string_literal(
                                        b"directory iterator cannot open directory",
                                    ))
                                    .to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            )),
                            LvalueRef::bind((p).clone()),
                            { (*ec.borrow()).clone() },
                        );
                        __p
                    },
                    "filesystem_error",
                    [
                        ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                        ("St12system_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St13runtime_error", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                        ("St9exception", |__p| {
                            Box::new((__p).map_non_null(|__p| {
                                field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                            }))
                        }),
                    ],
                )
            };
        }
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_filesystem_directory_iterator>>,
    ) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_10(
            field_ptr!(this, directory_),
            LvalueRef::bind(field_ptr!(_a0, directory_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, directory_)));
            }
        });
    }
    pub fn constructor_8(this: Ptr<Self>, _a0: RvalueRef<std_filesystem_directory_iterator>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_12(
            field_ptr!(this, directory_),
            RvalueRef::bind(field_ptr!(_a0, directory_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, directory_)));
            }
        });
    }
}
impl IteratorTraits for std_filesystem_directory_iterator {
    type DifferenceType = isize;
    type ValueType = std_filesystem_directory_entry;
    type Pointer = Ptr<std_filesystem_directory_entry>;
    type Reference = LvalueRef<Const<std_filesystem_directory_entry>>;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_filesystem_directory_iterator {
    fn default() -> Self {
        {
            std_filesystem_directory_iterator {
                directory_: <std_shared_ptr_std_filesystem___cpp2rust_directory_>::default(),
            }
        }
    }
}
pub fn begin_208(
    __return: Ptr<std_filesystem_directory_iterator>,
    it: ParameterObject<std_filesystem_directory_iterator>,
) {
    let it = it.as_pointer();
    std_filesystem_directory_iterator::constructor_8(
        __return.clone(),
        RvalueRef::bind((it).clone()),
    );
    return;
}
pub fn end_209(
    __return: Ptr<std_filesystem_directory_iterator>,
    _a0: ParameterObject<std_filesystem_directory_iterator>,
) {
    let _a0 = _a0.as_pointer();
    __return.write(<std_filesystem_directory_iterator>::default());
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_filesystem___cpp2rust_directory_stack {
    #[offset(0)]
    #[byte_size(24)]
    pub directories: CxxVector<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    #[offset(24)]
    #[byte_size(1)]
    pub options: std_filesystem_directory_options,
    #[offset(25)]
    pub pending: bool,
}
impl std_filesystem___cpp2rust_directory_stack {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_filesystem___cpp2rust_directory_stack>>,
    ) {
        let _a0 = _a0.const_cast();
        CxxVector::construct(
            field_ptr!(this, directories),
            ((field_ptr!(_a0, directories)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, directories)));
            }
        });
        field!(this, options).write(field!(_a0, options).read());
        field!(this, pending).write(field!(_a0, pending).read());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_filesystem___cpp2rust_directory_stack>,
    ) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, directories),
            ((field_ptr!(_a0, directories)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, directories)));
            }
        });
        field!(this, options).write({ (*_a0.upgrade().deref()).options });
        field!(this, pending).write({ (*_a0.upgrade().deref()).pending });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, directories), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, directories)));
            }
        });
        field!(this, options).write(std_filesystem_directory_options_none);
        field!(this, pending).write(true);
    }
}
pub fn operator_eq_210(
    a: LvalueRef<Const<std_filesystem_recursive_directory_iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let a = a.const_cast();
    return {
        operator_eq_106(
            LvalueRef::bind(field_ptr!(a, stack_)),
            Ptr::<()>::null().to_any(),
        )
    };
}
pub fn operator_eq_211(
    a: LvalueRef<Const<std_filesystem_recursive_directory_iterator>>,
    b: LvalueRef<Const<std_filesystem_recursive_directory_iterator>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_eq_104(
            LvalueRef::bind(field_ptr!(a, stack_)),
            LvalueRef::bind(field_ptr!(b, stack_)),
        )
    };
}
pub fn operator_ne_212(
    a: LvalueRef<Const<std_filesystem_recursive_directory_iterator>>,
    b: LvalueRef<Const<std_filesystem_recursive_directory_iterator>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({
        operator_eq_104(
            LvalueRef::bind(field_ptr!(a, stack_)),
            LvalueRef::bind(field_ptr!(b, stack_)),
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_filesystem_recursive_directory_iterator {
    #[offset(0)]
    #[byte_size(16)]
    stack_: std_shared_ptr_std_filesystem___cpp2rust_directory_stack_,
}
impl std_filesystem_recursive_directory_iterator {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, p: LvalueRef<Const<std_filesystem_path>>) {
        let p = p.const_cast();
        field!(this, stack_)
            .write(<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, stack_)));
            }
        });
        {
            std_filesystem_recursive_directory_iterator::open_21(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((p).clone()),
                std_filesystem_directory_options_none,
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut options: std_filesystem_directory_options,
    ) {
        let p = p.const_cast();
        field!(this, stack_)
            .write(<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, stack_)));
            }
        });
        {
            std_filesystem_recursive_directory_iterator::open_21(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((p).clone()),
                options,
            )
        };
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut options: std_filesystem_directory_options,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.const_cast();
        let ec = ec.as_pointer();
        field!(this, stack_)
            .write(<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, stack_)));
            }
        });
        {
            std_filesystem_recursive_directory_iterator::open_20(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((p).clone()),
                options,
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.const_cast();
        let ec = ec.as_pointer();
        field!(this, stack_)
            .write(<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, stack_)));
            }
        });
        {
            std_filesystem_recursive_directory_iterator::open_20(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((p).clone()),
                std_filesystem_directory_options_none,
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn options(this: LvalueRef<Const<Self>>) -> std_filesystem_directory_options {
        let this = this.const_cast();
        return field!(
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, stack_)),
                )
            },
            options
        )
        .read();
    }
    pub fn depth(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return ((((*({
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                LvalueRef::bind(field_ptr!(this, stack_)),
            )
        })
        .upgrade()
        .deref())
        .directories)
            .size()) as i32)
            - 1;
    }
    pub fn recursion_pending(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, stack_)),
                )
            },
            pending
        )
        .read();
    }
    pub fn disable_recursion_pending(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, stack_)),
                )
            },
            pending
        )
        .write(false);
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_directory_entry>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                    LvalueRef::bind({
                        ((*( { std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , stack_) ) , ) } ) .upgrade().deref()) . directories ).back()
                    }),
                )
            },
            entry
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std_filesystem_directory_entry> {
        let this = this.const_cast();
        return field_ptr!(
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                    LvalueRef::bind({
                        ((*( { std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , stack_) ) , ) } ) .upgrade().deref()) . directories ).back()
                    }),
                )
            },
            entry
        );
    }
    pub fn operator_inc_12(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_filesystem_recursive_directory_iterator> {
        let this = this.as_pointer();
        let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
        {
            std_filesystem_recursive_directory_iterator::increment(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(ec.as_pointer()),
            )
        };
        if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
            {
                temporary!(__tmp_208: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(
                            <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                        );
                        std_filesystem_filesystem_error::constructor_1(
                            __p.clone(),
                            LvalueRef::bind(temporary!(
                                __tmp_208 = Rc::new(RefCell::new({
                                    let mut __bytes = (Ptr::<i8>::from_string_literal(
                                        b"cannot increment recursive directory iterator",
                                    ))
                                    .to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            )),
                            { (*ec.borrow()).clone() },
                        );
                        __p
                    },
                    "filesystem_error",
                    [
                        ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                        ("St12system_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St13runtime_error", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                        ("St9exception", |__p| {
                            Box::new((__p).map_non_null(|__p| {
                                field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                            }))
                        }),
                    ],
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn increment(
        this: LvalueRef<Self>,
        ec: LvalueRef<std_error_code>,
    ) -> LvalueRef<std_filesystem_recursive_directory_iterator> {
        let this = this.as_pointer();
        let ec = ec.as_pointer();
        if !({
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::to_bool(LvalueRef::bind(
                field_ptr!(this, stack_),
            ))
        }) {
            {
                __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_invalid_argument)
            };
            return LvalueRef::bind((this).clone());
        }
        ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
        let mut pending: bool = field!(
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, stack_)),
                )
            },
            pending
        )
        .read();
        field!(
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, stack_)),
                )
            },
            pending
        )
        .write(true);
        if (pending)
            && ({
                std_filesystem_recursive_directory_iterator::should_recurse(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((ec).clone()),
                )
            })
        {
            object!(
                directory,
                std_shared_ptr_std_filesystem___cpp2rust_directory_,
                |directory| {
                    temporary!(__tmp_209: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_209 = Rc::new(RefCell::new({
                                std_filesystem_recursive_directory_iterator::skips_permission_denied(
                                    LvalueRef::bind(this.clone()),
                                )
                            }))
                        );
                        make_shared_101 ( directory.clone() , LvalueRef ::bind ( (  { std_filesystem_directory_entry::path ( LvalueRef::bind(  (  { std_filesystem_recursive_directory_iterator :: operator_deref ( LvalueRef::bind((this ).clone()) , ) }   ).const_cast()   ) , ) }   ).const_cast() ) , RvalueRef ::bind ( __tmp_209.as_pointer() ) , LvalueRef ::bind ( (ec ).clone() ) , )
                    }
                }
            );
            if { std_error_code::to_bool(LvalueRef::bind((ec).clone())) } {
                {
                    std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::reset(
                        LvalueRef::bind(field_ptr!(this, stack_)),
                    )
                };
                return LvalueRef::bind((this).clone());
            }
            if {
                std_filesystem___cpp2rust_directory::is_open(LvalueRef::bind({
                    std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                        LvalueRef::bind(directory.as_pointer()),
                    )
                }))
            } {
                CxxVector::push_back((field_ptr!(  { std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , stack_) ) , ) }   , directories) ).bind_lvalue(), (directory .as_pointer() ).bind_lvalue_const()) ;
            }
        }
        if { std_error_code::to_bool(LvalueRef::bind((ec).clone())) } {
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::reset(LvalueRef::bind(
                    field_ptr!(this, stack_),
                ))
            };
            return LvalueRef::bind((this).clone());
        }
        ({
            std_filesystem_recursive_directory_iterator::advance(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_14(
        this: LvalueRef<Self>,
        __return: Ptr<std_filesystem___cpp2rust_directory_entry_proxy>,
        mut _a0: i32,
    ) {
        let this = this.as_pointer();
        let old: Ptr<std_filesystem___cpp2rust_directory_entry_proxy> = __return.clone();
        std_filesystem___cpp2rust_directory_entry_proxy::constructor_1(
            __return.clone(),
            LvalueRef::bind(
                ({
                    std_filesystem_recursive_directory_iterator::operator_deref(LvalueRef::bind(
                        (this).clone(),
                    ))
                })
                .const_cast(),
            ),
        );
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_filesystem_recursive_directory_iterator::operator_inc_12(LvalueRef::bind(
            (this).clone(),
        ));
        _returned_old.release();
        return;
    }
    pub fn pop_15(this: LvalueRef<Self>, ec: LvalueRef<std_error_code>) {
        let this = this.as_pointer();
        let ec = ec.as_pointer();
        if !({
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::to_bool(LvalueRef::bind(
                field_ptr!(this, stack_),
            ))
        }) {
            {
                __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_invalid_argument)
            };
            return;
        }
        CxxVector::pop_back(
            (field_ptr!(
                {
                    std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                        LvalueRef::bind(field_ptr!(this, stack_)),
                    )
                },
                directories
            ))
            .bind_lvalue(),
        );
        if ((*({
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                LvalueRef::bind(field_ptr!(this, stack_)),
            )
        })
        .upgrade()
        .deref())
        .directories)
            .empty()
        {
            {
                std_error_code::clear(LvalueRef::bind((ec).clone()))
            };
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::reset(LvalueRef::bind(
                    field_ptr!(this, stack_),
                ))
            };
        } else {
            {
                std_filesystem_recursive_directory_iterator::advance(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((ec).clone()),
                )
            };
        }
    }
    pub fn pop_16(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut dereferenceable: bool = {
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::to_bool(LvalueRef::bind(
                field_ptr!(this, stack_),
            ))
        };
        let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
        {
            std_filesystem_recursive_directory_iterator::pop_15(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(ec.as_pointer()),
            )
        };
        if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
            {
                temporary!(__tmp_210: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(
                            <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                        );
                        std_filesystem_filesystem_error::constructor_1(
                            __p.clone(),
                            LvalueRef::bind(temporary!(
                                __tmp_210 = Rc::new(RefCell::new({
                                    let mut __bytes = (if dereferenceable { Ptr::<i8 >::from_string_literal(b"recursive directory iterator cannot pop" ) } else { Ptr::<i8 >::from_string_literal(b"non-dereferenceable recursive directory iterator cannot pop" ) } ).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            )),
                            { (*ec.borrow()).clone() },
                        );
                        __p
                    },
                    "filesystem_error",
                    [
                        ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                        ("St12system_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St13runtime_error", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                        ("St9exception", |__p| {
                            Box::new((__p).map_non_null(|__p| {
                                field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                            }))
                        }),
                    ],
                )
            };
        }
    }
    fn skips_permission_denied(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({
            operator_bitand_128(
                field!(
                    {
                        std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                            LvalueRef::bind(field_ptr!(this, stack_)),
                        )
                    },
                    options
                )
                .read(),
                std_filesystem_directory_options_skip_permission_denied,
            )
        }) != std_filesystem_directory_options_none;
    }
    fn should_recurse(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        let entry: Ptr<std_filesystem_directory_entry> = ({
            std_filesystem_recursive_directory_iterator::operator_deref(LvalueRef::bind(
                (this).clone(),
            ))
        })
        .const_cast();
        if !({
            std_filesystem_directory_entry::is_symlink_34(
                LvalueRef::bind((entry).clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) {
            return (!({ std_error_code::to_bool(LvalueRef::bind((ec).clone())) }))
                && ({
                    std_filesystem_directory_entry::is_directory_24(
                        LvalueRef::bind((entry).clone()),
                        LvalueRef::bind((ec).clone()),
                    )
                });
        }
        if ({
            operator_bitand_128(
                field!(
                    {
                        std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                            LvalueRef::bind(field_ptr!(this, stack_)),
                        )
                    },
                    options
                )
                .read(),
                std_filesystem_directory_options_follow_directory_symlink,
            )
        }) == std_filesystem_directory_options_none
        {
            return false;
        }
        let mut result: bool = {
            std_filesystem_directory_entry::is_directory_24(
                LvalueRef::bind((entry).clone()),
                LvalueRef::bind((ec).clone()),
            )
        };
        if { __cpp2rust_is_not_found_140(LvalueRef::bind((ec).clone())) } {
            {
                std_error_code::clear(LvalueRef::bind((ec).clone()))
            };
        }
        return result;
    }
    fn advance(this: LvalueRef<Self>, ec: LvalueRef<std_error_code>) {
        let this = this.as_pointer();
        let ec = ec.as_pointer();
        'loop_: while !({
            std_filesystem___cpp2rust_directory::advance(
                LvalueRef::bind({
                    std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                        LvalueRef::bind({
                            ((*( { std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , stack_) ) , ) } ) .upgrade().deref()) . directories ).back()
                        }),
                    )
                }),
                LvalueRef::bind((ec).clone()),
            )
        }) {
            if { std_error_code::to_bool(LvalueRef::bind((ec).clone())) } {
                {
                    std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::reset(
                        LvalueRef::bind(field_ptr!(this, stack_)),
                    )
                };
                return;
            }
            CxxVector::pop_back(
                (field_ptr!(
                    {
                        std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                            LvalueRef::bind(field_ptr!(this, stack_)),
                        )
                    },
                    directories
                ))
                .bind_lvalue(),
            );
            if ((*({
                std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, stack_)),
                )
            })
            .upgrade()
            .deref())
            .directories)
                .empty()
            {
                {
                    std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::reset(
                        LvalueRef::bind(field_ptr!(this, stack_)),
                    )
                };
                return;
            }
        }
    }
    fn open_20(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut options: std_filesystem_directory_options,
        ec: LvalueRef<std_error_code>,
    ) {
        let this = this.as_pointer();
        let p = p.const_cast();
        let ec = ec.as_pointer();
        object!(
            directory,
            std_shared_ptr_std_filesystem___cpp2rust_directory_,
            |directory| {
                temporary!(__tmp_211: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_211 = Rc::new(RefCell::new(
                            ({
                                operator_bitand_128(
                                    options,
                                    std_filesystem_directory_options_skip_permission_denied,
                                )
                            }) != std_filesystem_directory_options_none
                        ))
                    );
                    make_shared_101(
                        directory.clone(),
                        LvalueRef::bind((p).clone()),
                        RvalueRef::bind(__tmp_211.as_pointer()),
                        LvalueRef::bind((ec).clone()),
                    )
                }
            }
        );
        if ({
            std_filesystem___cpp2rust_directory::is_open(LvalueRef::bind({
                std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                    LvalueRef::bind(directory.as_pointer()),
                )
            }))
        }) && ({
            std_filesystem___cpp2rust_directory::advance(
                LvalueRef::bind({
                    std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                        LvalueRef::bind(directory.as_pointer()),
                    )
                }),
                LvalueRef::bind((ec).clone()),
            )
        }) {
            {
                temporary!(__tmp_212: Value<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_212, { make_shared_102(__tmp_212.as_pointer(),) });
                    assign!(*field_ptr!(this, stack_) = RvalueRef(__tmp_212))
                }
            };
            CxxVector::push_back(
                (field_ptr!(
                    {
                        std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                            LvalueRef::bind(field_ptr!(this, stack_)),
                        )
                    },
                    directories
                ))
                .bind_lvalue(),
                (directory.as_pointer()).bind_lvalue_const(),
            );
            field!(
                {
                    std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                        LvalueRef::bind(field_ptr!(this, stack_)),
                    )
                },
                options
            )
            .write(options);
        }
    }
    fn open_21(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut options: std_filesystem_directory_options,
    ) {
        let this = this.as_pointer();
        let p = p.const_cast();
        let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
        {
            std_filesystem_recursive_directory_iterator::open_20(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((p).clone()),
                options,
                LvalueRef::bind(ec.as_pointer()),
            )
        };
        if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
            {
                temporary!(__tmp_213: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(
                            <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                        );
                        std_filesystem_filesystem_error::constructor_2(
                            __p.clone(),
                            LvalueRef::bind(temporary!(
                                __tmp_213 = Rc::new(RefCell::new({
                                    let mut __bytes = (Ptr::<i8>::from_string_literal(
                                        b"recursive directory iterator cannot open directory",
                                    ))
                                    .to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            )),
                            LvalueRef::bind((p).clone()),
                            { (*ec.borrow()).clone() },
                        );
                        __p
                    },
                    "filesystem_error",
                    [
                        ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                        ("St12system_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St13runtime_error", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                        ("St9exception", |__p| {
                            Box::new((__p).map_non_null(|__p| {
                                field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                            }))
                        }),
                    ],
                )
            };
        }
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_filesystem_recursive_directory_iterator>>,
    ) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::constructor_10(
            field_ptr!(this, stack_),
            LvalueRef::bind(field_ptr!(_a0, stack_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, stack_)));
            }
        });
    }
    pub fn constructor_8(
        this: Ptr<Self>,
        _a0: RvalueRef<std_filesystem_recursive_directory_iterator>,
    ) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::constructor_12(
            field_ptr!(this, stack_),
            RvalueRef::bind(field_ptr!(_a0, stack_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, stack_)));
            }
        });
    }
}
impl IteratorTraits for std_filesystem_recursive_directory_iterator {
    type DifferenceType = isize;
    type ValueType = std_filesystem_directory_entry;
    type Pointer = Ptr<std_filesystem_directory_entry>;
    type Reference = LvalueRef<Const<std_filesystem_directory_entry>>;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_filesystem_recursive_directory_iterator {
    fn default() -> Self {
        {
            std_filesystem_recursive_directory_iterator {
                stack_: <std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>::default(),
            }
        }
    }
}
pub fn is_empty_213(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let mut st: std_filesystem_file_status =
        { status_143(LvalueRef::bind((p).clone()), LvalueRef::bind((ec).clone())) };
    if { std_error_code::to_bool(LvalueRef::bind((ec).clone())) } {
        return false;
    }
    let mut result: bool = {
        temporary!(__tmp_214: Value<std_filesystem_directory_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_215: Value<std_filesystem_directory_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        if { is_directory_134(st) } {
            {
                temporary!(
                    __tmp_214,
                    std_filesystem_directory_iterator::constructor_4(
                        __tmp_214.as_pointer(),
                        LvalueRef::bind((p).clone()),
                        LvalueRef::bind((ec).clone())
                    )
                );
                temporary!(
                    __tmp_215 =
                        Rc::new(RefCell::new(<std_filesystem_directory_iterator>::default()))
                );
                operator_eq_206(
                    LvalueRef::bind(__tmp_214.as_pointer()),
                    LvalueRef::bind(__tmp_215.as_pointer()),
                )
            }
        } else {
            ({ file_size_155(LvalueRef::bind((p).clone()), LvalueRef::bind((ec).clone())) })
                == 0_u64
        }
    };
    return (!({ std_error_code::to_bool(LvalueRef::bind((ec).clone())) })) && (result);
}
pub fn is_empty_214(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result: bool = {
        is_empty_213(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_216: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_216 = Rc::new(RefCell::new({
                                let mut __bytes = (Ptr::<i8>::from_string_literal(
                                    b"cannot check if file is empty",
                                ))
                                .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return result;
}
pub fn remove_all_215(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> u64 {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let mut st: std_filesystem_file_status =
        { symlink_status_145(LvalueRef::bind((p).clone()), LvalueRef::bind((ec).clone())) };
    if !({ exists_132(st) }) {
        if { status_known_131(st) } {
            {
                std_error_code::clear(LvalueRef::bind((ec).clone()))
            };
            return 0_u64;
        }
        return -1_i32 as u64;
    }
    let mut count: u64 = 0_u64;
    if { is_directory_134(st) } {
        object!(mut entries, CxxVector<std_filesystem_path>, |entries| {
            CxxVector::construct(entries, ())
        });
        object!(
            it,
            std_filesystem_directory_iterator::constructor_4(
                LvalueRef::bind((p).clone()),
                LvalueRef::bind((ec).clone())
            )
        );
        'loop_: while {
            temporary!(__tmp_217: Value<std_filesystem_directory_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (!({ std_error_code::to_bool(LvalueRef::bind((ec).clone())) }))
                && ({
                    temporary!(
                        __tmp_217 =
                            Rc::new(RefCell::new(<std_filesystem_directory_iterator>::default()))
                    );
                    operator_ne_207(
                        LvalueRef::bind(it.as_pointer()),
                        LvalueRef::bind(__tmp_217.as_pointer()),
                    )
                })
        } {
            CxxVector::push_back(
                &mut entries,
                (({
                    std_filesystem_directory_entry::path(LvalueRef::bind({
                        std_filesystem_directory_iterator::operator_arrow(LvalueRef::bind(
                            it.as_pointer(),
                        ))
                    }))
                })
                .const_cast())
                .bind_lvalue_const(),
            );
            {
                std_filesystem_directory_iterator::increment(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind((ec).clone()),
                )
            };
        }
        if { std_error_code::to_bool(LvalueRef::bind((ec).clone())) } {
            return -1_i32 as u64;
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (entries).size() {
                'for_body: {
                    count = {
                        (count).wrapping_add({
                            remove_all_215(
                                LvalueRef::bind((entries).element(i)),
                                LvalueRef::bind((ec).clone()),
                            )
                        })
                    };
                    if { std_error_code::to_bool(LvalueRef::bind((ec).clone())) } {
                        return -1_i32 as u64;
                    }
                }
                i.prefix_inc();
            }
        }
    }
    if { remove_192(LvalueRef::bind((p).clone()), LvalueRef::bind((ec).clone())) } {
        count.prefix_inc();
    }
    return if { std_error_code::to_bool(LvalueRef::bind((ec).clone())) } {
        -1_i32 as u64
    } else {
        count
    };
}
pub fn remove_all_216(p: LvalueRef<Const<std_filesystem_path>>) -> u64 {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result: u64 = {
        remove_all_215(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_218: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_218 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot remove all"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return result;
}
pub fn __cpp2rust_copy_contents_217(
    from: LvalueRef<Const<std_filesystem_path>>,
    to: LvalueRef<Const<std_filesystem_path>>,
    mut mode: u32,
    mut overwrite: bool,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let from = from.const_cast();
    let to = to.const_cast();
    let ec = ec.as_pointer();
    let mut in_: i32 = libcc2rs::c_open(
        { std_filesystem_path::c_str(LvalueRef::bind((from).clone())) },
        ::libc::O_RDONLY | ::libc::O_CLOEXEC,
        Box::<[VaArg]>::from([]),
    );
    if in_ == -1_i32 {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
        return false;
    }
    let mut out: i32 = libcc2rs::c_open(
        { std_filesystem_path::c_str(LvalueRef::bind((to).clone())) },
        ((::libc::O_WRONLY | ::libc::O_CREAT) | ::libc::O_CLOEXEC)
            | (if overwrite {
                ::libc::O_TRUNC
            } else {
                ::libc::O_EXCL
            }),
        Box::<[VaArg]>::from([(128).into()]),
    );
    if out == -1_i32 {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
        FdRegistry::close(in_);
        return false;
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    if libcc2rs::c_fchmod(out, mode) != 0 {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
    }
    let buffer: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..4096).map(|_| 0_i8).collect::<Box<[i8]>>()));
    'loop_: while !({ std_error_code::to_bool(LvalueRef::bind((ec).clone())) }) {
        let mut size: isize = libcc2rs::c_read(
            in_,
            (buffer.decay()).to_any(),
            ::std::mem::size_of::<[i8; 4096]>(),
        );
        if size == 0_isize {
            break;
        }
        if size < 0_isize {
            {
                __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
            };
            break;
        }
        let mut written: isize = 0_isize;
        'loop_: while written < size {
            let mut n: isize = libcc2rs::c_write(
                out,
                (buffer.decay().offset((written) as isize)).to_any(),
                (size - written) as usize,
            );
            if n < 0_isize {
                {
                    __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
                };
                break;
            }
            written += n;
        }
    }
    FdRegistry::close(in_);
    if (FdRegistry::close(out) != 0)
        && (!({ std_error_code::to_bool(LvalueRef::bind((ec).clone())) }))
    {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
    }
    return !({ std_error_code::to_bool(LvalueRef::bind((ec).clone())) });
}
pub fn __cpp2rust_has_218(
    mut options: std_filesystem_copy_options,
    mut option: std_filesystem_copy_options,
) -> bool {
    return ({ operator_bitand_126(options, option) }) != std_filesystem_copy_options_none;
}
pub fn copy_file_219(
    from: LvalueRef<Const<std_filesystem_path>>,
    to: LvalueRef<Const<std_filesystem_path>>,
    mut options: std_filesystem_copy_options,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let from = from.const_cast();
    let to = to.const_cast();
    let ec = ec.as_pointer();
    let mut skip: bool = { __cpp2rust_has_218(options, std_filesystem_copy_options_skip_existing) };
    let mut overwrite: bool =
        { __cpp2rust_has_218(options, std_filesystem_copy_options_overwrite_existing) };
    let mut update: bool =
        { __cpp2rust_has_218(options, std_filesystem_copy_options_update_existing) };
    if (((skip as i32) + (overwrite as i32)) + (update as i32)) > 1 {
        {
            __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_invalid_argument)
        };
        return false;
    }
    let to_stat: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    let mut to_exists: bool = {
        let mut __tmp_219 = { { std_filesystem_path::c_str(LvalueRef::bind((to).clone())) } };
        let mut __tmp_220 = { to_stat.as_pointer() };
        match (__tmp_219).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_220).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    } == 0;
    if !(to_exists) {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
        if !({ __cpp2rust_is_not_found_140(LvalueRef::bind((ec).clone())) }) {
            return false;
        }
        ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    } else if skip {
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
        return false;
    }
    let from_stat: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    if {
        let mut __tmp_221 = { { std_filesystem_path::c_str(LvalueRef::bind((from).clone())) } };
        let mut __tmp_222 = { from_stat.as_pointer() };
        match (__tmp_221).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_222).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    } != 0
    {
        {
            __cpp2rust_set_errno_138(LvalueRef::bind((ec).clone()))
        };
        return false;
    }
    if !((({ (*from_stat.borrow()).st_mode }) & 61440_u32) == ((32768) as u32)) {
        {
            __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_invalid_argument)
        };
        return false;
    }
    if to_exists {
        if !((({ (*to_stat.borrow()).st_mode }) & 61440_u32) == ((32768) as u32)) {
            {
                __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_invalid_argument)
            };
            return false;
        }
        if (({ (*to_stat.borrow()).st_dev } == { (*from_stat.borrow()).st_dev })
            && ({ (*to_stat.borrow()).st_ino } == { (*from_stat.borrow()).st_ino }))
            || ((!(overwrite)) && (!(update)))
        {
            {
                __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_file_exists)
            };
            return false;
        }
        if (update)
            && ((field!(field_ptr!(from_stat.as_pointer(), st_mtim), tv_sec).read()
                < field!(field_ptr!(to_stat.as_pointer(), st_mtim), tv_sec).read())
                || ((field!(field_ptr!(from_stat.as_pointer(), st_mtim), tv_sec).read()
                    == field!(field_ptr!(to_stat.as_pointer(), st_mtim), tv_sec).read())
                    && (field!(field_ptr!(from_stat.as_pointer(), st_mtim), tv_nsec).read()
                        <= field!(field_ptr!(to_stat.as_pointer(), st_mtim), tv_nsec).read())))
        {
            {
                std_error_code::clear(LvalueRef::bind((ec).clone()))
            };
            return false;
        }
    }
    return {
        __cpp2rust_copy_contents_217(
            LvalueRef::bind((from).clone()),
            LvalueRef::bind((to).clone()),
            { (*from_stat.borrow()).st_mode },
            (overwrite) || (update),
            LvalueRef::bind((ec).clone()),
        )
    };
}
pub fn copy_file_220(
    from: LvalueRef<Const<std_filesystem_path>>,
    to: LvalueRef<Const<std_filesystem_path>>,
    mut options: std_filesystem_copy_options,
) -> bool {
    let from = from.const_cast();
    let to = to.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result: bool = {
        copy_file_219(
            LvalueRef::bind((from).clone()),
            LvalueRef::bind((to).clone()),
            options,
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_223: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_3(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_223 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot copy file"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((from).clone()),
                        LvalueRef::bind((to).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
    return result;
}
pub fn __cpp2rust_copy_221(
    from: LvalueRef<Const<std_filesystem_path>>,
    to: LvalueRef<Const<std_filesystem_path>>,
    mut options: std_filesystem_copy_options,
    mut nested: bool,
    ec: LvalueRef<std_error_code>,
) {
    let from = from.const_cast();
    let to = to.const_cast();
    let ec = ec.as_pointer();
    let mut skip_symlinks: bool =
        { __cpp2rust_has_218(options, std_filesystem_copy_options_skip_symlinks) };
    let mut create_symlinks: bool =
        { __cpp2rust_has_218(options, std_filesystem_copy_options_create_symlinks) };
    let mut copy_symlinks: bool =
        { __cpp2rust_has_218(options, std_filesystem_copy_options_copy_symlinks) };
    let mut use_lstat: bool = (create_symlinks) || (skip_symlinks);
    let mut f: std_filesystem_file_status = if (use_lstat) || (copy_symlinks) {
        {
            symlink_status_145(
                LvalueRef::bind((from).clone()),
                LvalueRef::bind((ec).clone()),
            )
        }
    } else {
        {
            status_143(
                LvalueRef::bind((from).clone()),
                LvalueRef::bind((ec).clone()),
            )
        }
    };
    if { std_error_code::to_bool(LvalueRef::bind((ec).clone())) } {
        return;
    }
    let mut t: std_filesystem_file_status = if use_lstat {
        { symlink_status_145(LvalueRef::bind((to).clone()), LvalueRef::bind((ec).clone())) }
    } else {
        { status_143(LvalueRef::bind((to).clone()), LvalueRef::bind((ec).clone())) }
    };
    if !({ status_known_131(t) }) {
        return;
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    if ({ exists_132(t) })
        && ({
            equivalent_175(
                LvalueRef::bind((from).clone()),
                LvalueRef::bind((to).clone()),
                LvalueRef::bind((ec).clone()),
            )
        })
        && (!({ std_error_code::to_bool(LvalueRef::bind((ec).clone())) }))
    {
        {
            __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_file_exists)
        };
        return;
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    if ({ is_other_137(f) }) || ({ is_other_137(t) }) {
        {
            __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_invalid_argument)
        };
        return;
    }
    if ({ is_directory_134(f) }) && ({ is_regular_file_135(t) }) {
        {
            __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_is_a_directory)
        };
        return;
    }
    if { is_symlink_136(f) } {
        if skip_symlinks {
            return;
        }
        if (!({ exists_132(t) })) && (copy_symlinks) {
            {
                copy_symlink_184(
                    LvalueRef::bind((from).clone()),
                    LvalueRef::bind((to).clone()),
                    LvalueRef::bind((ec).clone()),
                )
            };
        } else {
            {
                __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_invalid_argument)
            };
        }
    } else if { is_regular_file_135(f) } {
        if { __cpp2rust_has_218(options, std_filesystem_copy_options_directories_only) } {
            return;
        }
        if create_symlinks {
            {
                create_symlink_179(
                    LvalueRef::bind((from).clone()),
                    LvalueRef::bind((to).clone()),
                    LvalueRef::bind((ec).clone()),
                )
            };
        } else if { __cpp2rust_has_218(options, std_filesystem_copy_options_create_hard_links) } {
            {
                create_hard_link_182(
                    LvalueRef::bind((from).clone()),
                    LvalueRef::bind((to).clone()),
                    LvalueRef::bind((ec).clone()),
                )
            };
        } else if { is_directory_134(t) } {
            {
                temporary!(__tmp_225: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_224: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_224, {
                        temporary!(__tmp_225, {
                            std_filesystem_path::filename(
                                LvalueRef::bind((from).clone()),
                                __tmp_225.as_pointer(),
                            )
                        });
                        operator_div_108(
                            __tmp_224.as_pointer(),
                            LvalueRef::bind((to).clone()),
                            LvalueRef::bind(__tmp_225.as_pointer()),
                        )
                    });
                    copy_file_219(
                        LvalueRef::bind((from).clone()),
                        LvalueRef::bind(__tmp_224.as_pointer()),
                        options,
                        LvalueRef::bind((ec).clone()),
                    )
                }
            };
        } else {
            {
                copy_file_219(
                    LvalueRef::bind((from).clone()),
                    LvalueRef::bind((to).clone()),
                    options,
                    LvalueRef::bind((ec).clone()),
                )
            };
        }
    } else if ({ is_directory_134(f) }) && (create_symlinks) {
        {
            __cpp2rust_set_139(LvalueRef::bind((ec).clone()), std_errc_is_a_directory)
        };
    } else if ({ is_directory_134(f) })
        && (({ __cpp2rust_has_218(options, std_filesystem_copy_options_recursive) })
            || ((options == std_filesystem_copy_options_none) && (!(nested))))
    {
        if (!({ exists_132(t) }))
            && (!({
                create_directory_189(
                    LvalueRef::bind((to).clone()),
                    LvalueRef::bind((from).clone()),
                    LvalueRef::bind((ec).clone()),
                )
            }))
        {
            return;
        }
        object!(
            it,
            std_filesystem_directory_iterator::constructor_4(
                LvalueRef::bind((from).clone()),
                LvalueRef::bind((ec).clone())
            )
        );
        'loop_: while {
            temporary!(__tmp_226: Value<std_filesystem_directory_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (!({ std_error_code::to_bool(LvalueRef::bind((ec).clone())) }))
                && ({
                    temporary!(
                        __tmp_226 =
                            Rc::new(RefCell::new(<std_filesystem_directory_iterator>::default()))
                    );
                    operator_ne_207(
                        LvalueRef::bind(it.as_pointer()),
                        LvalueRef::bind(__tmp_226.as_pointer()),
                    )
                })
        } {
            {
                temporary!(__tmp_228: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_227: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_227, {
                        temporary!(__tmp_228, {
                            std_filesystem_path::filename(
                                LvalueRef::bind(
                                    ({
                                        std_filesystem_directory_entry::path(LvalueRef::bind({
                                            std_filesystem_directory_iterator::operator_arrow(
                                                LvalueRef::bind(it.as_pointer()),
                                            )
                                        }))
                                    })
                                    .const_cast(),
                                ),
                                __tmp_228.as_pointer(),
                            )
                        });
                        operator_div_108(
                            __tmp_227.as_pointer(),
                            LvalueRef::bind((to).clone()),
                            LvalueRef::bind(__tmp_228.as_pointer()),
                        )
                    });
                    __cpp2rust_copy_221(
                        LvalueRef::bind(
                            ({
                                std_filesystem_directory_entry::path(LvalueRef::bind({
                                    std_filesystem_directory_iterator::operator_arrow(
                                        LvalueRef::bind(it.as_pointer()),
                                    )
                                }))
                            })
                            .const_cast(),
                        ),
                        LvalueRef::bind(__tmp_227.as_pointer()),
                        options,
                        true,
                        LvalueRef::bind((ec).clone()),
                    )
                }
            };
            if !({ std_error_code::to_bool(LvalueRef::bind((ec).clone())) }) {
                {
                    std_filesystem_directory_iterator::increment(
                        LvalueRef::bind(it.as_pointer()),
                        LvalueRef::bind((ec).clone()),
                    )
                };
            }
        }
    }
}
pub fn copy_222(
    from: LvalueRef<Const<std_filesystem_path>>,
    to: LvalueRef<Const<std_filesystem_path>>,
    mut options: std_filesystem_copy_options,
    ec: LvalueRef<std_error_code>,
) {
    let from = from.const_cast();
    let to = to.const_cast();
    let ec = ec.as_pointer();
    {
        __cpp2rust_copy_221(
            LvalueRef::bind((from).clone()),
            LvalueRef::bind((to).clone()),
            options,
            false,
            LvalueRef::bind((ec).clone()),
        )
    };
}
pub fn copy_223(
    from: LvalueRef<Const<std_filesystem_path>>,
    to: LvalueRef<Const<std_filesystem_path>>,
    mut options: std_filesystem_copy_options,
) {
    let from = from.const_cast();
    let to = to.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    {
        copy_222(
            LvalueRef::bind((from).clone()),
            LvalueRef::bind((to).clone()),
            options,
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_229: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_3(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_229 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot copy")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((from).clone()),
                        LvalueRef::bind((to).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            )
        };
    }
}
pub fn write_224(p: LvalueRef<Const<std_filesystem_path>>, s: LvalueRef<Const<Vec<i8>>>) {
    let p = p.const_cast();
    let s = s.const_cast();
    object!(o, Stream, |o| ({
        basic_ofstream_construct_225(o.clone(), LvalueRef::bind((p).clone()), Stream::OUT)
    }));
    {
        let mut __tmp_230 = { (*s.upgrade().deref()).clone() };
        (*o.borrow_mut()).put_str(&string_bytes(&__tmp_230));
    };
}
pub fn read_226(__return: Ptr<Vec<i8>>, p: LvalueRef<Const<std_filesystem_path>>) {
    let p = p.const_cast();
    object!(i, Stream, |i| ({
        basic_ifstream_construct_227(i.clone(), LvalueRef::bind((p).clone()), Stream::IN)
    }));
    let s: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_s = DestroyGuard::new(&s);
    {
        (*i.borrow_mut()).get_line(&mut (*s.borrow_mut()), b'\n');
    };
    __return.write((*s.borrow_mut()).take_chars());
    return;
}
pub fn attempt_228(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_233, mut __tmp_234,) => { {__tmp_233.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_234 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_232, mut __tmp_235,) => { {__tmp_232.with_mut(|__v: &mut Stream| __v.put( __tmp_235  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_231,) => { {__tmp_231.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_229(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_238, mut __tmp_239,) => { {__tmp_238.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_239 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_237, mut __tmp_240,) => { {__tmp_237.with_mut(|__v: &mut Stream| __v.put( __tmp_240  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_236,) => { {__tmp_236.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_230(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_243, mut __tmp_244,) => { {__tmp_243.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_244 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_242, mut __tmp_245,) => { {__tmp_242.with_mut(|__v: &mut Stream| __v.put( __tmp_245  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_241,) => { {__tmp_241.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_231(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_248, mut __tmp_249,) => { {__tmp_248.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_249 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_247, mut __tmp_250,) => { {__tmp_247.with_mut(|__v: &mut Stream| __v.put( __tmp_250  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_246,) => { {__tmp_246.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_232(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_253, mut __tmp_254,) => { {__tmp_253.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_254 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_252, mut __tmp_255,) => { {__tmp_252.with_mut(|__v: &mut Stream| __v.put( __tmp_255  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_251,) => { {__tmp_251.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_233(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_258, mut __tmp_259,) => { {__tmp_258.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_259 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_257, mut __tmp_260,) => { {__tmp_257.with_mut(|__v: &mut Stream| __v.put( __tmp_260  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_256,) => { {__tmp_256.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_234(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_263, mut __tmp_264,) => { {__tmp_263.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_264 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_262, mut __tmp_265,) => { {__tmp_262.with_mut(|__v: &mut Stream| __v.put( __tmp_265  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_261,) => { {__tmp_261.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_235(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_268, mut __tmp_269,) => { {__tmp_268.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_269 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_267, mut __tmp_270,) => { {__tmp_267.with_mut(|__v: &mut Stream| __v.put( __tmp_270  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_266,) => { {__tmp_266.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_236(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_273, mut __tmp_274,) => { {__tmp_273.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_274 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_272, mut __tmp_275,) => { {__tmp_272.with_mut(|__v: &mut Stream| __v.put( __tmp_275  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_271,) => { {__tmp_271.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_237(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_278, mut __tmp_279,) => { {__tmp_278.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_279 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_277, mut __tmp_280,) => { {__tmp_277.with_mut(|__v: &mut Stream| __v.put( __tmp_280  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_276,) => { {__tmp_276.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_238(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_283, mut __tmp_284,) => { {__tmp_283.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_284 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_282, mut __tmp_285,) => { {__tmp_282.with_mut(|__v: &mut Stream| __v.put( __tmp_285  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_281,) => { {__tmp_281.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_239(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_288, mut __tmp_289,) => { {__tmp_288.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_289 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_287, mut __tmp_290,) => { {__tmp_287.with_mut(|__v: &mut Stream| __v.put( __tmp_290  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_286,) => { {__tmp_286.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_240(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_293, mut __tmp_294,) => { {__tmp_293.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_294 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_292, mut __tmp_295,) => { {__tmp_292.with_mut(|__v: &mut Stream| __v.put( __tmp_295  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_291,) => { {__tmp_291.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_241(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_298, mut __tmp_299,) => { {__tmp_298.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_299 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_297, mut __tmp_300,) => { {__tmp_297.with_mut(|__v: &mut Stream| __v.put( __tmp_300  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_296,) => { {__tmp_296.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_242(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_303, mut __tmp_304,) => { {__tmp_303.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_304 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_302, mut __tmp_305,) => { {__tmp_302.with_mut(|__v: &mut Stream| __v.put( __tmp_305  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_301,) => { {__tmp_301.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_243(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_308, mut __tmp_309,) => { {__tmp_308.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_309 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_307, mut __tmp_310,) => { {__tmp_307.with_mut(|__v: &mut Stream| __v.put( __tmp_310  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_306,) => { {__tmp_306.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_244(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_313, mut __tmp_314,) => { {__tmp_313.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_314 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_312, mut __tmp_315,) => { {__tmp_312.with_mut(|__v: &mut Stream| __v.put( __tmp_315  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_311,) => { {__tmp_311.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_245(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_318, mut __tmp_319,) => { {__tmp_318.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_319 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_317, mut __tmp_320,) => { {__tmp_317.with_mut(|__v: &mut Stream| __v.put( __tmp_320  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_316,) => { {__tmp_316.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_246(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_323, mut __tmp_324,) => { {__tmp_323.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_324 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_322, mut __tmp_325,) => { {__tmp_322.with_mut(|__v: &mut Stream| __v.put( __tmp_325  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_321,) => { {__tmp_321.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_247(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_328, mut __tmp_329,) => { {__tmp_328.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_329 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_327, mut __tmp_330,) => { {__tmp_327.with_mut(|__v: &mut Stream| __v.put( __tmp_330  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_326,) => { {__tmp_326.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_248(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_333, mut __tmp_334,) => { {__tmp_333.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_334 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_332, mut __tmp_335,) => { {__tmp_332.with_mut(|__v: &mut Stream| __v.put( __tmp_335  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_331,) => { {__tmp_331.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_249(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_338, mut __tmp_339,) => { {__tmp_338.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_339 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_337, mut __tmp_340,) => { {__tmp_337.with_mut(|__v: &mut Stream| __v.put( __tmp_340  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_336,) => { {__tmp_336.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_250(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_343, mut __tmp_344,) => { {__tmp_343.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_344 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_342, mut __tmp_345,) => { {__tmp_342.with_mut(|__v: &mut Stream| __v.put( __tmp_345  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_341,) => { {__tmp_341.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_251(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_348, mut __tmp_349,) => { {__tmp_348.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_349 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_347, mut __tmp_350,) => { {__tmp_347.with_mut(|__v: &mut Stream| __v.put( __tmp_350  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_346,) => { {__tmp_346.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_252(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_353, mut __tmp_354,) => { {__tmp_353.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_354 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_352, mut __tmp_355,) => { {__tmp_352.with_mut(|__v: &mut Stream| __v.put( __tmp_355  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_351,) => { {__tmp_351.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_253(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_358, mut __tmp_359,) => { {__tmp_358.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_359 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_357, mut __tmp_360,) => { {__tmp_357.with_mut(|__v: &mut Stream| __v.put( __tmp_360  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_356,) => { {__tmp_356.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_254(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_363, mut __tmp_364,) => { {__tmp_363.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_364 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_362, mut __tmp_365,) => { {__tmp_362.with_mut(|__v: &mut Stream| __v.put( __tmp_365  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_361,) => { {__tmp_361.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_255(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_368, mut __tmp_369,) => { {__tmp_368.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_369 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_367, mut __tmp_370,) => { {__tmp_367.with_mut(|__v: &mut Stream| __v.put( __tmp_370  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_366,) => { {__tmp_366.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_256(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_373, mut __tmp_374,) => { {__tmp_373.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_374 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_372, mut __tmp_375,) => { {__tmp_372.with_mut(|__v: &mut Stream| __v.put( __tmp_375  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_371,) => { {__tmp_371.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_257(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_378, mut __tmp_379,) => { {__tmp_378.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_379 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_377, mut __tmp_380,) => { {__tmp_377.with_mut(|__v: &mut Stream| __v.put( __tmp_380  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_376,) => { {__tmp_376.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_258(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_383, mut __tmp_384,) => { {__tmp_383.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_384 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_382, mut __tmp_385,) => { {__tmp_382.with_mut(|__v: &mut Stream| __v.put( __tmp_385  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_381,) => { {__tmp_381.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_259(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_388, mut __tmp_389,) => { {__tmp_388.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_389 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_387, mut __tmp_390,) => { {__tmp_387.with_mut(|__v: &mut Stream| __v.put( __tmp_390  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_386,) => { {__tmp_386.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_260(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_393, mut __tmp_394,) => { {__tmp_393.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_394 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_392, mut __tmp_395,) => { {__tmp_392.with_mut(|__v: &mut Stream| __v.put( __tmp_395  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_391,) => { {__tmp_391.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_261(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_398, mut __tmp_399,) => { {__tmp_398.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_399 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_397, mut __tmp_400,) => { {__tmp_397.with_mut(|__v: &mut Stream| __v.put( __tmp_400  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_396,) => { {__tmp_396.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_262(mut name: Ptr<i8>, f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || {
        {
            (*f.borrow()).call()
        };
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b" ok\n")))
                });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<std_filesystem_filesystem_error>>("NSt10filesystem16filesystem_errorE")
            {
                let e: Ptr<std_filesystem_filesystem_error> = (__thrown).clone();
                match ((  { operator_shl_111 ( LvalueRef ::bind ( (  { operator_shl_111 ( LvalueRef ::bind ( { match ({ match ({ {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name )));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b": " ) )));libcc2rs::cout() } } , {   { std_filesystem_filesystem_error::what_virtual ( LvalueRef::bind((e ).clone()) , ) }    },) { (__tmp_403, mut __tmp_404,) => { {__tmp_403.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_404 )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" | " ) )));libcc2rs::cout() } } , {   { std_error_code::value ( LvalueRef::bind((  { std_system_error::code ( LvalueRef::bind(field_ptr!(e , __base) ) , ) }   ).const_cast() ) , ) }    },) { (__tmp_402, mut __tmp_405,) => { {__tmp_402.with_mut(|__v: &mut Stream| __v.put( __tmp_405  ));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path1 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_filesystem_error::path2 ( LvalueRef::bind((e ).clone()) , ) }   ).const_cast() ) , ) }   ).as_pointer() ,) { (__tmp_401,) => { {__tmp_401.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn list_263(p: LvalueRef<Const<std_filesystem_path>>, mut o: std_filesystem_directory_options) {
    let p = p.const_cast();
    object!(mut names, CxxVector<Vec<i8>>, |names| CxxVector::construct(
        names,
        ()
    ));
    {
        object!(
            it,
            std_filesystem_recursive_directory_iterator::constructor_3(
                LvalueRef::bind((p).clone()),
                o
            )
        );
        'loop_: while {
            temporary!(__tmp_406: Value<std_filesystem_recursive_directory_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_406 = Rc::new(RefCell::new(
                        <std_filesystem_recursive_directory_iterator>::default()
                    ))
                );
                operator_ne_212(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_406.as_pointer()),
                )
            }
        } {
            'for_body: {
                if {
                    temporary!(__tmp_407: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_408: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(__tmp_407, {
                            std_filesystem_path::filename ( LvalueRef::bind((  { std_filesystem_directory_entry::path ( LvalueRef::bind(  { std_filesystem_recursive_directory_iterator :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) }   ) , ) }   ).const_cast() ) , __tmp_407.as_pointer() , )
                        });
                        temporary!(
                            __tmp_408,
                            std_filesystem_path::constructor_7(
                                __tmp_408.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"skipme"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        operator_eq_109(
                            LvalueRef::bind(__tmp_407.as_pointer()),
                            LvalueRef::bind(__tmp_408.as_pointer()),
                        )
                    }
                } {
                    {
                        std_filesystem_recursive_directory_iterator::disable_recursion_pending(
                            LvalueRef::bind(it.as_pointer()),
                        )
                    };
                }
                {
                    temporary!(__tmp_411: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_410: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_412: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_409: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::push_back( &mut names  , (temporary!(__tmp_409 = Rc::new(RefCell::new({let mut __s =  {let mut __tmp2 =  {let mut __s =  i32::format_into(   { std_filesystem_recursive_directory_iterator::depth ( LvalueRef::bind(it .as_pointer() ) , ) }    , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>()  ; __s.append_chars(( *temporary!(__tmp_410,   { std_filesystem_path::string ( LvalueRef::bind(temporary!(__tmp_411,   { std_filesystem_path::lexically_relative ( LvalueRef::bind((  { std_filesystem_directory_entry::path ( LvalueRef::bind(  { std_filesystem_recursive_directory_iterator :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) }   ) , ) }   ).const_cast() ) , __tmp_411.as_pointer() , LvalueRef ::bind ( (p ).clone() ) , ) }   )) , __tmp_410.as_pointer() , ) }   ) .upgrade().deref()  ).chars()); __s}  ; __tmp2.pop(); (  if   { std_filesystem_directory_entry::is_directory_23 ( LvalueRef::bind(  { std_filesystem_recursive_directory_iterator :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) }   ) , ) }   { Ptr::<i8 >::from_string_literal(b"/" ) } else { if   { std_filesystem_directory_entry::is_symlink_33 ( LvalueRef::bind(  { std_filesystem_recursive_directory_iterator :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) }   ) , ) }   { Ptr::<i8 >::from_string_literal(b"@" ) } else { Ptr::<i8 >::from_string_literal(b"" ) } }   ).with_c_str(|__s| __tmp2.extend_from_slice(__s)); __tmp2.push(0); __tmp2}  ; __s.append_chars(( *temporary!(__tmp_412 = Rc::new(RefCell::new(  if   { std_filesystem_directory_entry::is_regular_file_29 ( LvalueRef::bind(  { std_filesystem_recursive_directory_iterator :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) }   ) , ) }   { u64::format_into(   { std_filesystem_directory_entry::file_size_35 ( LvalueRef::bind(  { std_filesystem_recursive_directory_iterator :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) }   ) , ) }    , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() } else { {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"" ) ).to_c_bytes(); __bytes.push(0); __bytes} }   ))) .upgrade().deref()  ).chars()); __s} )))).bind_rvalue())
                };
            }
            std_filesystem_recursive_directory_iterator::operator_inc_12(LvalueRef::bind(
                it.as_pointer(),
            ));
        }
    }
    {
        temporary!(__tmp_413: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_414: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_413 = Rc::new(RefCell::new((names).begin()))))
                .bind_parameter_object();
            let __last = (temporary!(__tmp_414 = Rc::new(RefCell::new((names).end()))))
                .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Vec<i8>> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    {
        let __begin1: Value<RandomAccessIterator<Vec<i8>>> = Rc::new(RefCell::new((names).begin()));
        let __end1: Value<RandomAccessIterator<Vec<i8>>> = Rc::new(RefCell::new((names).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let n: Ptr<Vec<i8>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(&(*n.upgrade().deref())))
                    });
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(root, std_filesystem_path, |root| {
        temporary!(__tmp_416: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_415: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_419: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_418: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_417: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_415, {
                temporary!(__tmp_416, {
                    temp_directory_path_203(__tmp_416.as_pointer())
                });
                canonical_170(
                    __tmp_415.as_pointer(),
                    LvalueRef::bind(__tmp_416.as_pointer()),
                )
            });
            temporary!(
                __tmp_417,
                std_filesystem_path::constructor_4(
                    __tmp_417.as_pointer(),
                    RvalueRef::bind(temporary!(
                        __tmp_418 = Rc::new(RefCell::new({
                            let mut __s = (Ptr::<i8>::from_string_literal(b"cpp2rust_filesystem_"))
                                .to_c_bytes();
                            __s.extend_from_slice(
                                &(*temporary!(
                                    __tmp_419 = Rc::new(RefCell::new(
                                        i32::format_into(
                                            ::std::process::id() as i32,
                                            &mut std::fmt::NumBuffer::new()
                                        )
                                        .bytes()
                                        .map(|__b| __b as i8)
                                        .chain([0])
                                        .collect::<Vec<_>>()
                                    ))
                                )
                                .upgrade()
                                .deref()),
                            );
                            __s
                        }))
                    )),
                    std_filesystem_path_format_auto_format
                )
            );
            operator_div_108(
                root.clone(),
                LvalueRef::bind(__tmp_415.as_pointer()),
                LvalueRef::bind(__tmp_417.as_pointer()),
            )
        }
    });
    {
        remove_all_216(LvalueRef::bind(root.as_pointer()))
    };
    {
        temporary!(__tmp_428: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_427: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_431: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_430: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_434: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_433: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        match (
                            match (
                                {
                                    let mut __tmp_425 =
                                        { { exists_147(LvalueRef::bind(root.as_pointer())) } };
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put(__tmp_425));
                                    libcc2rs::cout()
                                },
                                {
                                    {
                                        temporary!(__tmp_427, {
                                            temporary!(
                                                __tmp_428,
                                                std_filesystem_path::constructor_7(
                                                    __tmp_428.as_pointer(),
                                                    Ptr::<i8>::from_string_literal(b"a/b/c"),
                                                    std_filesystem_path_format_auto_format
                                                )
                                            );
                                            operator_div_108(
                                                __tmp_427.as_pointer(),
                                                LvalueRef::bind(root.as_pointer()),
                                                LvalueRef::bind(__tmp_428.as_pointer()),
                                            )
                                        });
                                        create_directories_191(LvalueRef::bind(
                                            __tmp_427.as_pointer(),
                                        ))
                                    }
                                },
                            ) {
                                (__tmp_424, mut __tmp_426) => {
                                    __tmp_424.with_mut(|__v: &mut Stream| __v.put(__tmp_426));
                                    (__tmp_424).clone()
                                }
                            },
                            {
                                {
                                    temporary!(__tmp_430, {
                                        temporary!(
                                            __tmp_431,
                                            std_filesystem_path::constructor_7(
                                                __tmp_431.as_pointer(),
                                                Ptr::<i8>::from_string_literal(b"a/b/c/"),
                                                std_filesystem_path_format_auto_format
                                            )
                                        );
                                        operator_div_108(
                                            __tmp_430.as_pointer(),
                                            LvalueRef::bind(root.as_pointer()),
                                            LvalueRef::bind(__tmp_431.as_pointer()),
                                        )
                                    });
                                    create_directories_191(LvalueRef::bind(__tmp_430.as_pointer()))
                                }
                            },
                        ) {
                            (__tmp_423, mut __tmp_429) => {
                                __tmp_423.with_mut(|__v: &mut Stream| __v.put(__tmp_429));
                                (__tmp_423).clone()
                            }
                        },
                        {
                            {
                                temporary!(__tmp_433, {
                                    temporary!(
                                        __tmp_434,
                                        std_filesystem_path::constructor_7(
                                            __tmp_434.as_pointer(),
                                            Ptr::<i8>::from_string_literal(b"a"),
                                            std_filesystem_path_format_auto_format
                                        )
                                    );
                                    operator_div_108(
                                        __tmp_433.as_pointer(),
                                        LvalueRef::bind(root.as_pointer()),
                                        LvalueRef::bind(__tmp_434.as_pointer()),
                                    )
                                });
                                create_directory_188(LvalueRef::bind(__tmp_433.as_pointer()))
                            }
                        },
                    ) {
                        (__tmp_422, mut __tmp_432) => {
                            __tmp_422.with_mut(|__v: &mut Stream| __v.put(__tmp_432));
                            (__tmp_422).clone()
                        }
                    },
                    { { exists_147(LvalueRef::bind(root.as_pointer())) } },
                ) {
                    (__tmp_421, mut __tmp_435) => {
                        __tmp_421.with_mut(|__v: &mut Stream| __v.put(__tmp_435));
                        (__tmp_421).clone()
                    }
                },
                { { is_directory_150(LvalueRef::bind(root.as_pointer())) } },
            ) {
                (__tmp_420, mut __tmp_436) => {
                    __tmp_420.with_mut(|__v: &mut Stream| __v.put(__tmp_436));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    {
        current_path_166(LvalueRef::bind(root.as_pointer()))
    };
    {
        temporary!(__tmp_439: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_442: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_441: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_440: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (({
            let _os: Ptr<Stream> = {
                let mut __tmp_438 = {
                    {
                        temporary!(__tmp_439, { current_path_164(__tmp_439.as_pointer(),) });
                        operator_eq_109(
                            LvalueRef::bind(__tmp_439.as_pointer()),
                            LvalueRef::bind(root.as_pointer()),
                        )
                    }
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_438));
                libcc2rs::cout()
            };
            temporary!(__tmp_440, {
                std_filesystem_path::lexically_relative(
                    LvalueRef::bind(temporary!(__tmp_441, {
                        temporary!(
                            __tmp_442,
                            std_filesystem_path::constructor_7(
                                __tmp_442.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"x"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        absolute_168(
                            __tmp_441.as_pointer(),
                            LvalueRef::bind(__tmp_442.as_pointer()),
                        )
                    })),
                    __tmp_440.as_pointer(),
                    LvalueRef::bind(root.as_pointer()),
                )
            });
            operator_shl_111(
                LvalueRef::bind(_os),
                LvalueRef::bind(__tmp_440.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_437,) => {
                __tmp_437.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    {
        temporary!(__tmp_443: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_444: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_443,
                std_filesystem_path::constructor_7(
                    __tmp_443.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"f.txt"),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_444 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"hello world")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            write_224(
                LvalueRef::bind(__tmp_443.as_pointer()),
                LvalueRef::bind(__tmp_444.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_445: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_446: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_445,
                std_filesystem_path::constructor_7(
                    __tmp_445.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a/g.txt"),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_446 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"gee")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            write_224(
                LvalueRef::bind(__tmp_445.as_pointer()),
                LvalueRef::bind(__tmp_446.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_447: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_448: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_447,
                std_filesystem_path::constructor_7(
                    __tmp_447.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a/b/h"),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_448 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            write_224(
                LvalueRef::bind(__tmp_447.as_pointer()),
                LvalueRef::bind(__tmp_448.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_449: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_449,
                std_filesystem_path::constructor_7(
                    __tmp_449.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a/skipme"),
                    std_filesystem_path_format_auto_format
                )
            );
            create_directory_188(LvalueRef::bind(__tmp_449.as_pointer()))
        }
    };
    {
        temporary!(__tmp_450: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_451: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_450,
                std_filesystem_path::constructor_7(
                    __tmp_450.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a/skipme/z"),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_451 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"zz")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            write_224(
                LvalueRef::bind(__tmp_450.as_pointer()),
                LvalueRef::bind(__tmp_451.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_452: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_453: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_452,
                std_filesystem_path::constructor_7(
                    __tmp_452.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"f.txt"),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_453,
                std_filesystem_path::constructor_7(
                    __tmp_453.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"link"),
                    std_filesystem_path_format_auto_format
                )
            );
            create_symlink_180(
                LvalueRef::bind(__tmp_452.as_pointer()),
                LvalueRef::bind(__tmp_453.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_454: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_455: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_454,
                std_filesystem_path::constructor_7(
                    __tmp_454.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a/b"),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_455,
                std_filesystem_path::constructor_7(
                    __tmp_455.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"dlink"),
                    std_filesystem_path_format_auto_format
                )
            );
            create_directory_symlink_181(
                LvalueRef::bind(__tmp_454.as_pointer()),
                LvalueRef::bind(__tmp_455.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_456: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_457: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_456,
                std_filesystem_path::constructor_7(
                    __tmp_456.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"f.txt"),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_457,
                std_filesystem_path::constructor_7(
                    __tmp_457.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"hard"),
                    std_filesystem_path_format_auto_format
                )
            );
            create_hard_link_183(
                LvalueRef::bind(__tmp_456.as_pointer()),
                LvalueRef::bind(__tmp_457.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_458: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_459: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_458,
                std_filesystem_path::constructor_7(
                    __tmp_458.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"nowhere"),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_459,
                std_filesystem_path::constructor_7(
                    __tmp_459.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"dangling"),
                    std_filesystem_path_format_auto_format
                )
            );
            create_symlink_180(
                LvalueRef::bind(__tmp_458.as_pointer()),
                LvalueRef::bind(__tmp_459.as_pointer()),
            )
        }
    };
    {
        list_263(
            LvalueRef::bind(root.as_pointer()),
            std_filesystem_directory_options_none,
        )
    };
    {
        list_263(
            LvalueRef::bind(root.as_pointer()),
            std_filesystem_directory_options_follow_directory_symlink,
        )
    };
    let mut n: i32 = 0;
    {
        temporary!(__tmp_460: Value<std_filesystem_directory_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<std_filesystem_directory_iterator> = {
            temporary!(__tmp_461: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(
                __tmp_460,
                std_filesystem_directory_iterator::constructor_2(
                    __tmp_460.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_461,
                        std_filesystem_path::constructor_7(
                            __tmp_461.as_pointer(),
                            Ptr::<i8>::from_string_literal(b"."),
                            std_filesystem_path_format_auto_format
                        )
                    ))
                )
            )
        };
        object!(__begin1, std_filesystem_directory_iterator, |__begin1| {
            temporary!(__tmp_462: Value<std_filesystem_directory_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_462,
                    std_filesystem_directory_iterator::constructor_7(
                        __tmp_462.as_pointer(),
                        LvalueRef::bind((__range1).clone())
                    )
                );
                begin_208(
                    __begin1.clone(),
                    ParameterObject::bind(__tmp_462.as_pointer()),
                )
            }
        });
        object!(__end1, std_filesystem_directory_iterator, |__end1| {
            temporary!(__tmp_463: Value<std_filesystem_directory_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_463,
                    std_filesystem_directory_iterator::constructor_7(
                        __tmp_463.as_pointer(),
                        LvalueRef::bind((__range1).clone())
                    )
                );
                end_209(
                    __end1.clone(),
                    ParameterObject::bind(__tmp_463.as_pointer()),
                )
            }
        });
        'loop_: while {
            operator_ne_207(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        } {
            'for_body: {
                let e: Ptr<std_filesystem_directory_entry> = ({
                    std_filesystem_directory_iterator::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .const_cast();
                n.postfix_inc();
                if {
                    temporary!(__tmp_464: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_465: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(__tmp_464, {
                            std_filesystem_path::filename(
                                LvalueRef::bind(
                                    ({
                                        std_filesystem_directory_entry::path(LvalueRef::bind(
                                            (e).clone(),
                                        ))
                                    })
                                    .const_cast(),
                                ),
                                __tmp_464.as_pointer(),
                            )
                        });
                        temporary!(
                            __tmp_465,
                            std_filesystem_path::constructor_7(
                                __tmp_465.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        operator_eq_109(
                            LvalueRef::bind(__tmp_464.as_pointer()),
                            LvalueRef::bind(__tmp_465.as_pointer()),
                        )
                    }
                } {
                    {
                        temporary!(__tmp_468: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        match (
                            match (
                                ({
                                    let _os: Ptr<Stream> = ({
                                        operator_shl_204(
                                            LvalueRef::bind(libcc2rs::cout()),
                                            LvalueRef::bind((e).clone()),
                                        )
                                    })
                                    .as_pointer();
                                    temporary!(__tmp_468, {
                                        std_filesystem_path::stem(
                                            LvalueRef::bind(
                                                ({
                                                    std_filesystem_directory_entry::path(
                                                        LvalueRef::bind((e).clone()),
                                                    )
                                                })
                                                .const_cast(),
                                            ),
                                            __tmp_468.as_pointer(),
                                        )
                                    });
                                    operator_shl_111(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(__tmp_468.as_pointer()),
                                    )
                                })
                                .as_pointer(),
                                {
                                    {
                                        std_filesystem_directory_entry::exists_17(LvalueRef::bind(
                                            (e).clone(),
                                        ))
                                    }
                                },
                            ) {
                                (__tmp_467, mut __tmp_469) => {
                                    __tmp_467.with_mut(|__v: &mut Stream| __v.put(__tmp_469));
                                    (__tmp_467).clone()
                                }
                            },
                        ) {
                            (__tmp_466,) => {
                                __tmp_466.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                            }
                        }
                    };
                }
            }
            std_filesystem_directory_iterator::operator_inc_8(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(n));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        temporary!(__tmp_481: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_483: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_485: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_487: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_489: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_491: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_493: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_495: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_497: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_499: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_501: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        match (
                            match (
                                match (
                                    match (
                                        match (
                                            match (
                                                match (
                                                    {
                                                        let mut __tmp_480 = {
                                                            {
                                                                temporary!(__tmp_481, std_filesystem_path::constructor_7(__tmp_481.as_pointer(), Ptr::<i8 >::from_string_literal(b"f.txt" ) , std_filesystem_path_format_auto_format ) );
                                                                file_size_156(LvalueRef::bind(
                                                                    __tmp_481.as_pointer(),
                                                                ))
                                                            }
                                                        };
                                                        libcc2rs::cout().with_mut(
                                                            |__v: &mut Stream| __v.put(__tmp_480),
                                                        );
                                                        libcc2rs::cout()
                                                    },
                                                    {
                                                        {
                                                            temporary!(__tmp_483, std_filesystem_path::constructor_7(__tmp_483.as_pointer(), Ptr::<i8 >::from_string_literal(b"f.txt" ) , std_filesystem_path_format_auto_format ) );
                                                            hard_link_count_158(LvalueRef::bind(
                                                                __tmp_483.as_pointer(),
                                                            ))
                                                        }
                                                    },
                                                ) {
                                                    (__tmp_479, mut __tmp_482) => {
                                                        __tmp_479.with_mut(|__v: &mut Stream| {
                                                            __v.put(__tmp_482)
                                                        });
                                                        (__tmp_479).clone()
                                                    }
                                                },
                                                {
                                                    {
                                                        temporary!(__tmp_485, std_filesystem_path::constructor_7(__tmp_485.as_pointer(), Ptr::<i8 >::from_string_literal(b"link" ) , std_filesystem_path_format_auto_format ) );
                                                        is_symlink_154(LvalueRef::bind(
                                                            __tmp_485.as_pointer(),
                                                        ))
                                                    }
                                                },
                                            ) {
                                                (__tmp_478, mut __tmp_484) => {
                                                    __tmp_478.with_mut(|__v: &mut Stream| {
                                                        __v.put(__tmp_484)
                                                    });
                                                    (__tmp_478).clone()
                                                }
                                            },
                                            {
                                                {
                                                    temporary!(
                                                        __tmp_487,
                                                        std_filesystem_path::constructor_7(
                                                            __tmp_487.as_pointer(),
                                                            Ptr::<i8>::from_string_literal(b"link"),
                                                            std_filesystem_path_format_auto_format
                                                        )
                                                    );
                                                    is_regular_file_153(LvalueRef::bind(
                                                        __tmp_487.as_pointer(),
                                                    ))
                                                }
                                            },
                                        ) {
                                            (__tmp_477, mut __tmp_486) => {
                                                __tmp_477.with_mut(|__v: &mut Stream| {
                                                    __v.put(__tmp_486)
                                                });
                                                (__tmp_477).clone()
                                            }
                                        },
                                        {
                                            {
                                                temporary!(
                                                    __tmp_489,
                                                    std_filesystem_path::constructor_7(
                                                        __tmp_489.as_pointer(),
                                                        Ptr::<i8>::from_string_literal(b"dangling"),
                                                        std_filesystem_path_format_auto_format
                                                    )
                                                );
                                                is_symlink_154(LvalueRef::bind(
                                                    __tmp_489.as_pointer(),
                                                ))
                                            }
                                        },
                                    ) {
                                        (__tmp_476, mut __tmp_488) => {
                                            __tmp_476
                                                .with_mut(|__v: &mut Stream| __v.put(__tmp_488));
                                            (__tmp_476).clone()
                                        }
                                    },
                                    {
                                        {
                                            temporary!(
                                                __tmp_491,
                                                std_filesystem_path::constructor_7(
                                                    __tmp_491.as_pointer(),
                                                    Ptr::<i8>::from_string_literal(b"dangling"),
                                                    std_filesystem_path_format_auto_format
                                                )
                                            );
                                            exists_147(LvalueRef::bind(__tmp_491.as_pointer()))
                                        }
                                    },
                                ) {
                                    (__tmp_475, mut __tmp_490) => {
                                        __tmp_475.with_mut(|__v: &mut Stream| __v.put(__tmp_490));
                                        (__tmp_475).clone()
                                    }
                                },
                                {
                                    {
                                        temporary!(
                                            __tmp_493,
                                            std_filesystem_path::constructor_7(
                                                __tmp_493.as_pointer(),
                                                Ptr::<i8>::from_string_literal(b"a/b/h"),
                                                std_filesystem_path_format_auto_format
                                            )
                                        );
                                        is_empty_214(LvalueRef::bind(__tmp_493.as_pointer()))
                                    }
                                },
                            ) {
                                (__tmp_474, mut __tmp_492) => {
                                    __tmp_474.with_mut(|__v: &mut Stream| __v.put(__tmp_492));
                                    (__tmp_474).clone()
                                }
                            },
                            {
                                {
                                    temporary!(
                                        __tmp_495,
                                        std_filesystem_path::constructor_7(
                                            __tmp_495.as_pointer(),
                                            Ptr::<i8>::from_string_literal(b"a/b/c"),
                                            std_filesystem_path_format_auto_format
                                        )
                                    );
                                    is_empty_214(LvalueRef::bind(__tmp_495.as_pointer()))
                                }
                            },
                        ) {
                            (__tmp_473, mut __tmp_494) => {
                                __tmp_473.with_mut(|__v: &mut Stream| __v.put(__tmp_494));
                                (__tmp_473).clone()
                            }
                        },
                        {
                            {
                                temporary!(
                                    __tmp_497,
                                    std_filesystem_path::constructor_7(
                                        __tmp_497.as_pointer(),
                                        Ptr::<i8>::from_string_literal(b"a"),
                                        std_filesystem_path_format_auto_format
                                    )
                                );
                                is_empty_214(LvalueRef::bind(__tmp_497.as_pointer()))
                            }
                        },
                    ) {
                        (__tmp_472, mut __tmp_496) => {
                            __tmp_472.with_mut(|__v: &mut Stream| __v.put(__tmp_496));
                            (__tmp_472).clone()
                        }
                    },
                    {
                        {
                            temporary!(
                                __tmp_499,
                                std_filesystem_path::constructor_7(
                                    __tmp_499.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"/dev/null"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            is_other_152(LvalueRef::bind(__tmp_499.as_pointer()))
                        }
                    },
                ) {
                    (__tmp_471, mut __tmp_498) => {
                        __tmp_471.with_mut(|__v: &mut Stream| __v.put(__tmp_498));
                        (__tmp_471).clone()
                    }
                },
                {
                    {
                        temporary!(
                            __tmp_501,
                            std_filesystem_path::constructor_7(
                                __tmp_501.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"/dev/null"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        is_character_file_149(LvalueRef::bind(__tmp_501.as_pointer()))
                    }
                },
            ) {
                (__tmp_470, mut __tmp_500) => {
                    __tmp_470.with_mut(|__v: &mut Stream| __v.put(__tmp_500));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    {
        temporary!(__tmp_506: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_505: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_509: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_508: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_507: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_512: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_511: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_510: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_514: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_515: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_513: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_517: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_518: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_516: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_520: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_521: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_523: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_524: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            match (
                match (
                    ({
                        let _os: Ptr<Stream> = ({
                            let _os: Ptr<Stream> = ({
                                let _os: Ptr<Stream> = ({
                                    let _os: Ptr<Stream> = ({
                                        temporary!(__tmp_505, {
                                            temporary!(
                                                __tmp_506,
                                                std_filesystem_path::constructor_7(
                                                    __tmp_506.as_pointer(),
                                                    Ptr::<i8>::from_string_literal(b"link"),
                                                    std_filesystem_path_format_auto_format
                                                )
                                            );
                                            read_symlink_178(
                                                __tmp_505.as_pointer(),
                                                LvalueRef::bind(__tmp_506.as_pointer()),
                                            )
                                        });
                                        operator_shl_111(
                                            LvalueRef::bind(libcc2rs::cout()),
                                            LvalueRef::bind(__tmp_505.as_pointer()),
                                        )
                                    })
                                    .as_pointer();
                                    temporary!(__tmp_507, {
                                        std_filesystem_path::lexically_relative(
                                            LvalueRef::bind(temporary!(__tmp_508, {
                                                temporary!(
                                                    __tmp_509,
                                                    std_filesystem_path::constructor_7(
                                                        __tmp_509.as_pointer(),
                                                        Ptr::<i8>::from_string_literal(
                                                            b"a/../link"
                                                        ),
                                                        std_filesystem_path_format_auto_format
                                                    )
                                                );
                                                canonical_170(
                                                    __tmp_508.as_pointer(),
                                                    LvalueRef::bind(__tmp_509.as_pointer()),
                                                )
                                            })),
                                            __tmp_507.as_pointer(),
                                            LvalueRef::bind(root.as_pointer()),
                                        )
                                    });
                                    operator_shl_111(
                                        LvalueRef::bind(_os),
                                        LvalueRef::bind(__tmp_507.as_pointer()),
                                    )
                                })
                                .as_pointer();
                                temporary!(__tmp_510, {
                                    std_filesystem_path::lexically_relative(
                                        LvalueRef::bind(temporary!(__tmp_511, {
                                            temporary!(
                                                __tmp_512,
                                                std_filesystem_path::constructor_7(
                                                    __tmp_512.as_pointer(),
                                                    Ptr::<i8>::from_string_literal(b"a/zz/../y/q"),
                                                    std_filesystem_path_format_auto_format
                                                )
                                            );
                                            weakly_canonical_172(
                                                __tmp_511.as_pointer(),
                                                LvalueRef::bind(__tmp_512.as_pointer()),
                                            )
                                        })),
                                        __tmp_510.as_pointer(),
                                        LvalueRef::bind(root.as_pointer()),
                                    )
                                });
                                operator_shl_111(
                                    LvalueRef::bind(_os),
                                    LvalueRef::bind(__tmp_510.as_pointer()),
                                )
                            })
                            .as_pointer();
                            temporary!(__tmp_513, {
                                temporary!(
                                    __tmp_514,
                                    std_filesystem_path::constructor_7(
                                        __tmp_514.as_pointer(),
                                        Ptr::<i8>::from_string_literal(b"a/b"),
                                        std_filesystem_path_format_auto_format
                                    )
                                );
                                temporary!(
                                    __tmp_515,
                                    std_filesystem_path::constructor_7(
                                        __tmp_515.as_pointer(),
                                        Ptr::<i8>::from_string_literal(b"a/skipme"),
                                        std_filesystem_path_format_auto_format
                                    )
                                );
                                relative_173(
                                    __tmp_513.as_pointer(),
                                    LvalueRef::bind(__tmp_514.as_pointer()),
                                    LvalueRef::bind(__tmp_515.as_pointer()),
                                )
                            });
                            operator_shl_111(
                                LvalueRef::bind(_os),
                                LvalueRef::bind(__tmp_513.as_pointer()),
                            )
                        })
                        .as_pointer();
                        temporary!(__tmp_516, {
                            temporary!(
                                __tmp_517,
                                std_filesystem_path::constructor_7(
                                    __tmp_517.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"f.txt"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            temporary!(__tmp_518, { current_path_164(__tmp_518.as_pointer(),) });
                            proximate_174(
                                __tmp_516.as_pointer(),
                                LvalueRef::bind(__tmp_517.as_pointer()),
                                LvalueRef::bind(__tmp_518.as_pointer()),
                            )
                        });
                        operator_shl_111(
                            LvalueRef::bind(_os),
                            LvalueRef::bind(__tmp_516.as_pointer()),
                        )
                    })
                    .as_pointer(),
                    {
                        {
                            temporary!(
                                __tmp_520,
                                std_filesystem_path::constructor_7(
                                    __tmp_520.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"f.txt"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            temporary!(
                                __tmp_521,
                                std_filesystem_path::constructor_7(
                                    __tmp_521.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"hard"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            equivalent_176(
                                LvalueRef::bind(__tmp_520.as_pointer()),
                                LvalueRef::bind(__tmp_521.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_504, mut __tmp_519) => {
                        __tmp_504.with_mut(|__v: &mut Stream| __v.put(__tmp_519));
                        (__tmp_504).clone()
                    }
                },
                {
                    {
                        temporary!(
                            __tmp_523,
                            std_filesystem_path::constructor_7(
                                __tmp_523.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_524,
                            std_filesystem_path::constructor_7(
                                __tmp_524.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"a/g.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        equivalent_176(
                            LvalueRef::bind(__tmp_523.as_pointer()),
                            LvalueRef::bind(__tmp_524.as_pointer()),
                        )
                    }
                },
            ) {
                (__tmp_503, mut __tmp_522) => {
                    __tmp_503.with_mut(|__v: &mut Stream| __v.put(__tmp_522));
                    (__tmp_503).clone()
                }
            },
        ) {
            (__tmp_502,) => {
                __tmp_502.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    {
        temporary!(__tmp_530: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_531: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_533: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_535: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_536: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_538: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_539: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_541: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        match (
                            {
                                let mut __tmp_529 = {
                                    {
                                        temporary!(
                                            __tmp_530,
                                            std_filesystem_path::constructor_7(
                                                __tmp_530.as_pointer(),
                                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                                std_filesystem_path_format_auto_format
                                            )
                                        );
                                        temporary!(
                                            __tmp_531,
                                            std_filesystem_path::constructor_7(
                                                __tmp_531.as_pointer(),
                                                Ptr::<i8>::from_string_literal(b"copy"),
                                                std_filesystem_path_format_auto_format
                                            )
                                        );
                                        copy_file_220(
                                            LvalueRef::bind(__tmp_530.as_pointer()),
                                            LvalueRef::bind(__tmp_531.as_pointer()),
                                            std_filesystem_copy_options_none,
                                        )
                                    }
                                };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_529));
                                libcc2rs::cout()
                            },
                            {
                                {
                                    let __v: Value<Vec<i8>> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    {
                                        temporary!(
                                            __tmp_533,
                                            std_filesystem_path::constructor_7(
                                                __tmp_533.as_pointer(),
                                                Ptr::<i8>::from_string_literal(b"copy"),
                                                std_filesystem_path_format_auto_format
                                            )
                                        );
                                        read_226(
                                            __v.as_pointer(),
                                            LvalueRef::bind(__tmp_533.as_pointer()),
                                        )
                                    };
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                }
                            },
                        ) {
                            (__tmp_528, mut __tmp_532) => {
                                __tmp_528.with_mut(|__v: &mut Stream| {
                                    __v.put_str(&string_bytes(&__tmp_532))
                                });
                                (__tmp_528).clone()
                            }
                        },
                        {
                            {
                                temporary!(
                                    __tmp_535,
                                    std_filesystem_path::constructor_7(
                                        __tmp_535.as_pointer(),
                                        Ptr::<i8>::from_string_literal(b"a/g.txt"),
                                        std_filesystem_path_format_auto_format
                                    )
                                );
                                temporary!(
                                    __tmp_536,
                                    std_filesystem_path::constructor_7(
                                        __tmp_536.as_pointer(),
                                        Ptr::<i8>::from_string_literal(b"copy"),
                                        std_filesystem_path_format_auto_format
                                    )
                                );
                                copy_file_220(
                                    LvalueRef::bind(__tmp_535.as_pointer()),
                                    LvalueRef::bind(__tmp_536.as_pointer()),
                                    std_filesystem_copy_options_skip_existing,
                                )
                            }
                        },
                    ) {
                        (__tmp_527, mut __tmp_534) => {
                            __tmp_527.with_mut(|__v: &mut Stream| __v.put(__tmp_534));
                            (__tmp_527).clone()
                        }
                    },
                    {
                        {
                            temporary!(
                                __tmp_538,
                                std_filesystem_path::constructor_7(
                                    __tmp_538.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"a/g.txt"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            temporary!(
                                __tmp_539,
                                std_filesystem_path::constructor_7(
                                    __tmp_539.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"copy"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            copy_file_220(
                                LvalueRef::bind(__tmp_538.as_pointer()),
                                LvalueRef::bind(__tmp_539.as_pointer()),
                                std_filesystem_copy_options_overwrite_existing,
                            )
                        }
                    },
                ) {
                    (__tmp_526, mut __tmp_537) => {
                        __tmp_526.with_mut(|__v: &mut Stream| __v.put(__tmp_537));
                        (__tmp_526).clone()
                    }
                },
                {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        {
                            temporary!(
                                __tmp_541,
                                std_filesystem_path::constructor_7(
                                    __tmp_541.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"copy"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            read_226(__v.as_pointer(), LvalueRef::bind(__tmp_541.as_pointer()))
                        };
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                },
            ) {
                (__tmp_525, mut __tmp_540) => {
                    __tmp_525.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_540)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    {
        temporary!(__tmp_542: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_543: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_542,
                std_filesystem_path::constructor_7(
                    __tmp_542.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a"),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_543,
                std_filesystem_path::constructor_7(
                    __tmp_543.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a2"),
                    std_filesystem_path_format_auto_format
                )
            );
            copy_223(
                LvalueRef::bind(__tmp_542.as_pointer()),
                LvalueRef::bind(__tmp_543.as_pointer()),
                std_filesystem_copy_options_recursive,
            )
        }
    };
    {
        temporary!(__tmp_544: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_544,
                std_filesystem_path::constructor_7(
                    __tmp_544.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a2"),
                    std_filesystem_path_format_auto_format
                )
            );
            list_263(
                LvalueRef::bind(__tmp_544.as_pointer()),
                std_filesystem_directory_options_none,
            )
        }
    };
    {
        temporary!(__tmp_545: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_546: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_545,
                std_filesystem_path::constructor_7(
                    __tmp_545.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a"),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_546,
                std_filesystem_path::constructor_7(
                    __tmp_546.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a3"),
                    std_filesystem_path_format_auto_format
                )
            );
            copy_223(
                LvalueRef::bind(__tmp_545.as_pointer()),
                LvalueRef::bind(__tmp_546.as_pointer()),
                std_filesystem_copy_options_none,
            )
        }
    };
    {
        temporary!(__tmp_547: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_547,
                std_filesystem_path::constructor_7(
                    __tmp_547.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a3"),
                    std_filesystem_path_format_auto_format
                )
            );
            list_263(
                LvalueRef::bind(__tmp_547.as_pointer()),
                std_filesystem_directory_options_none,
            )
        }
    };
    {
        temporary!(__tmp_548: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_549: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_548,
                std_filesystem_path::constructor_7(
                    __tmp_548.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"f.txt"),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_549,
                std_filesystem_path::constructor_7(
                    __tmp_549.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a3"),
                    std_filesystem_path_format_auto_format
                )
            );
            copy_223(
                LvalueRef::bind(__tmp_548.as_pointer()),
                LvalueRef::bind(__tmp_549.as_pointer()),
                std_filesystem_copy_options_none,
            )
        }
    };
    {
        temporary!(__tmp_550: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_551: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_550,
                std_filesystem_path::constructor_7(
                    __tmp_550.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"link"),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_551,
                std_filesystem_path::constructor_7(
                    __tmp_551.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"link2"),
                    std_filesystem_path_format_auto_format
                )
            );
            copy_223(
                LvalueRef::bind(__tmp_550.as_pointer()),
                LvalueRef::bind(__tmp_551.as_pointer()),
                std_filesystem_copy_options_copy_symlinks,
            )
        }
    };
    {
        temporary!(__tmp_555: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_554: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_557: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            match (
                ({
                    temporary!(__tmp_554, {
                        temporary!(
                            __tmp_555,
                            std_filesystem_path::constructor_7(
                                __tmp_555.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"link2"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        read_symlink_178(
                            __tmp_554.as_pointer(),
                            LvalueRef::bind(__tmp_555.as_pointer()),
                        )
                    });
                    operator_shl_111(
                        LvalueRef::bind(libcc2rs::cout()),
                        LvalueRef::bind(__tmp_554.as_pointer()),
                    )
                })
                .as_pointer(),
                {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        {
                            temporary!(
                                __tmp_557,
                                std_filesystem_path::constructor_7(
                                    __tmp_557.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"a3/f.txt"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            read_226(__v.as_pointer(), LvalueRef::bind(__tmp_557.as_pointer()))
                        };
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                },
            ) {
                (__tmp_553, mut __tmp_556) => {
                    __tmp_553.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_556)));
                    (__tmp_553).clone()
                }
            },
        ) {
            (__tmp_552,) => {
                __tmp_552.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    {
        temporary!(__tmp_558: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_559: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_558,
                std_filesystem_path::constructor_7(
                    __tmp_558.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a"),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_559,
                std_filesystem_path::constructor_7(
                    __tmp_559.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a4"),
                    std_filesystem_path_format_auto_format
                )
            );
            copy_223(
                LvalueRef::bind(__tmp_558.as_pointer()),
                LvalueRef::bind(__tmp_559.as_pointer()),
                {
                    operator_bitor_127(
                        std_filesystem_copy_options_recursive,
                        std_filesystem_copy_options_directories_only,
                    )
                },
            )
        }
    };
    {
        temporary!(__tmp_560: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_560,
                std_filesystem_path::constructor_7(
                    __tmp_560.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a4"),
                    std_filesystem_path_format_auto_format
                )
            );
            list_263(
                LvalueRef::bind(__tmp_560.as_pointer()),
                std_filesystem_directory_options_none,
            )
        }
    };
    {
        temporary!(__tmp_561: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_562: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_561,
                std_filesystem_path::constructor_7(
                    __tmp_561.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"copy"),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_562,
                std_filesystem_path::constructor_7(
                    __tmp_562.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"moved"),
                    std_filesystem_path_format_auto_format
                )
            );
            rename_195(
                LvalueRef::bind(__tmp_561.as_pointer()),
                LvalueRef::bind(__tmp_562.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_563: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_563,
                std_filesystem_path::constructor_7(
                    __tmp_563.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"moved"),
                    std_filesystem_path_format_auto_format
                )
            );
            resize_file_197(LvalueRef::bind(__tmp_563.as_pointer()), 2_u64)
        }
    };
    {
        temporary!(__tmp_566: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_568: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_565 = {
                        {
                            temporary!(
                                __tmp_566,
                                std_filesystem_path::constructor_7(
                                    __tmp_566.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"copy"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            exists_147(LvalueRef::bind(__tmp_566.as_pointer()))
                        }
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_565));
                    libcc2rs::cout()
                },
                {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        {
                            temporary!(
                                __tmp_568,
                                std_filesystem_path::constructor_7(
                                    __tmp_568.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"moved"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            read_226(__v.as_pointer(), LvalueRef::bind(__tmp_568.as_pointer()))
                        };
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                },
            ) {
                (__tmp_564, mut __tmp_567) => {
                    __tmp_564.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_567)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    {
        temporary!(__tmp_569: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_569,
                std_filesystem_path::constructor_7(
                    __tmp_569.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"moved"),
                    std_filesystem_path_format_auto_format
                )
            );
            permissions_199(
                LvalueRef::bind(__tmp_569.as_pointer()),
                {
                    operator_bitor_121(
                        std_filesystem_perms_owner_read,
                        std_filesystem_perms_owner_write,
                    )
                },
                std_filesystem_perm_options_replace,
            )
        }
    };
    {
        temporary!(__tmp_573: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_572: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.with_flags(Stream::OCT, Stream::BASEFIELD));
                libcc2rs::cout()
            },
            {
                ({
                    std_filesystem_file_status::permissions_4(LvalueRef::bind(temporary!(
                        __tmp_572 = Rc::new(RefCell::new({
                            temporary!(
                                __tmp_573,
                                std_filesystem_path::constructor_7(
                                    __tmp_573.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"moved"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            status_144(LvalueRef::bind(__tmp_573.as_pointer()))
                        }))
                    )))
                }) as i32
            },
        ) {
            (__tmp_570, mut __tmp_571) => {
                __tmp_570.with_mut(|__v: &mut Stream| __v.put(__tmp_571));
            }
        }
    };
    {
        temporary!(__tmp_574: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_574,
                std_filesystem_path::constructor_7(
                    __tmp_574.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"moved"),
                    std_filesystem_path_format_auto_format
                )
            );
            permissions_199(
                LvalueRef::bind(__tmp_574.as_pointer()),
                std_filesystem_perms_group_all,
                std_filesystem_perm_options_add,
            )
        }
    };
    {
        temporary!(__tmp_578: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_577: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                libcc2rs::cout()
            },
            {
                ({
                    std_filesystem_file_status::permissions_4(LvalueRef::bind(temporary!(
                        __tmp_577 = Rc::new(RefCell::new({
                            temporary!(
                                __tmp_578,
                                std_filesystem_path::constructor_7(
                                    __tmp_578.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"moved"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            status_144(LvalueRef::bind(__tmp_578.as_pointer()))
                        }))
                    )))
                }) as i32
            },
        ) {
            (__tmp_575, mut __tmp_576) => {
                __tmp_575.with_mut(|__v: &mut Stream| __v.put(__tmp_576));
            }
        }
    };
    {
        temporary!(__tmp_579: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_579,
                std_filesystem_path::constructor_7(
                    __tmp_579.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"moved"),
                    std_filesystem_path_format_auto_format
                )
            );
            permissions_199(
                LvalueRef::bind(__tmp_579.as_pointer()),
                std_filesystem_perms_owner_write,
                std_filesystem_perm_options_remove,
            )
        }
    };
    {
        temporary!(__tmp_583: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_582: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                match (
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            std_filesystem_file_status::permissions_4(LvalueRef::bind(temporary!(
                                __tmp_582 = Rc::new(RefCell::new({
                                    temporary!(
                                        __tmp_583,
                                        std_filesystem_path::constructor_7(
                                            __tmp_583.as_pointer(),
                                            Ptr::<i8>::from_string_literal(b"moved"),
                                            std_filesystem_path_format_auto_format
                                        )
                                    );
                                    status_144(LvalueRef::bind(__tmp_583.as_pointer()))
                                }))
                            )))
                        }) as i32
                    },
                ) {
                    (__tmp_580, mut __tmp_581) => {
                        __tmp_580.with_mut(|__v: &mut Stream| __v.put(__tmp_581));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.with_flags(Stream::DEC, Stream::BASEFIELD)
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    let t : Value<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new({ temporary!(__tmp_584: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_584, std_filesystem_path::constructor_7(__tmp_584.as_pointer(), Ptr::<i8 >::from_string_literal(b"moved" ) , std_filesystem_path_format_auto_format ) ); last_write_time_160 ( LvalueRef ::bind ( __tmp_584.as_pointer() ) , ) }   } )) ;
    {
        temporary!(__tmp_585: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_587: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_586: Value<std_chrono_duration_long__std_ratio_3600__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_585,
                std_filesystem_path::constructor_7(
                    __tmp_585.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"moved"),
                    std_filesystem_path_format_auto_format
                )
            );
            last_write_time_162(LvalueRef::bind(__tmp_585.as_pointer()), {
                temporary!(
                    __tmp_586,
                    std_chrono_duration_long__std_ratio_3600__1__::constructor_3_2(
                        __tmp_586.as_pointer(),
                        LvalueRef::bind(temporary!(__tmp_587 = Rc::new(RefCell::new(1))))
                    )
                );
                operator_sub_45(
                    LvalueRef::bind(t.as_pointer()),
                    LvalueRef::bind(__tmp_586.as_pointer()),
                )
            })
        }
    };
    {
        temporary!(__tmp_593: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_592: Value<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_591: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_595: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_594: Value<std_chrono_duration_long__std_ratio_3600__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_598: Value<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_597: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_600: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_599: Value<std_chrono_duration_long__std_ratio_60__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_602: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_603: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_590 = {
                            {
                                temporary!(
                                    __tmp_591 = Rc::new(RefCell::new({
                                        temporary!(
                                            __tmp_592 = Rc::new(RefCell::new({
                                                temporary!(
                                                    __tmp_593,
                                                    std_filesystem_path::constructor_7(
                                                        __tmp_593.as_pointer(),
                                                        Ptr::<i8>::from_string_literal(b"moved"),
                                                        std_filesystem_path_format_auto_format
                                                    )
                                                );
                                                last_write_time_160(LvalueRef::bind(
                                                    __tmp_593.as_pointer(),
                                                ))
                                            }))
                                        );
                                        operator_sub_46(
                                            LvalueRef::bind(t.as_pointer()),
                                            LvalueRef::bind(__tmp_592.as_pointer()),
                                        )
                                    }))
                                );
                                temporary!(
                                    __tmp_594,
                                    std_chrono_duration_long__std_ratio_3600__1__::constructor_3_2(
                                        __tmp_594.as_pointer(),
                                        LvalueRef::bind(temporary!(
                                            __tmp_595 = Rc::new(RefCell::new(1))
                                        ))
                                    )
                                );
                                operator_eq_43(
                                    LvalueRef::bind(__tmp_591.as_pointer()),
                                    LvalueRef::bind(__tmp_594.as_pointer()),
                                )
                            }
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_590));
                        libcc2rs::cout()
                    },
                    {
                        libcc2rs::is_lt({
                            temporary!(
                                __tmp_597 = Rc::new(RefCell::new({
                                    temporary!(
                                        __tmp_598 = Rc::new(RefCell::new({
                                            std_filesystem___file_clock::now()
                                        }))
                                    );
                                    operator_sub_46(
                                        LvalueRef::bind(__tmp_598.as_pointer()),
                                        LvalueRef::bind(t.as_pointer()),
                                    )
                                }))
                            );
                            temporary!(
                                __tmp_599,
                                std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                                    __tmp_599.as_pointer(),
                                    LvalueRef::bind(temporary!(
                                        __tmp_600 = Rc::new(RefCell::new(5))
                                    ))
                                )
                            );
                            operator_cmp_44(
                                LvalueRef::bind(__tmp_597.as_pointer()),
                                LvalueRef::bind(__tmp_599.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_589, mut __tmp_596) => {
                        __tmp_589.with_mut(|__v: &mut Stream| __v.put(__tmp_596));
                        (__tmp_589).clone()
                    }
                },
                {
                    {
                        temporary!(
                            __tmp_602,
                            std_filesystem_path::constructor_7(
                                __tmp_602.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"moved"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_603,
                            std_filesystem_path::constructor_7(
                                __tmp_603.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        copy_file_220(
                            LvalueRef::bind(__tmp_602.as_pointer()),
                            LvalueRef::bind(__tmp_603.as_pointer()),
                            std_filesystem_copy_options_update_existing,
                        )
                    }
                },
            ) {
                (__tmp_588, mut __tmp_601) => {
                    __tmp_588.with_mut(|__v: &mut Stream| __v.put(__tmp_601));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    {
        temporary!(__tmp_614: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_618: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_621: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_623: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_625: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_628: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_627: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        match (
                            match (
                                match (
                                    match (
                                        match (
                                            match (
                                                {
                                                    let mut __tmp_613 = {
                                                        {
                                                            temporary!(__tmp_614, std_filesystem_path::constructor_7(__tmp_614.as_pointer(), Ptr::<i8 >::from_string_literal(b"none" ) , std_filesystem_path_format_auto_format ) );
                                                            file_size_155(
                                                                LvalueRef::bind(
                                                                    __tmp_614.as_pointer(),
                                                                ),
                                                                LvalueRef::bind(ec.as_pointer()),
                                                            )
                                                        }
                                                    };
                                                    libcc2rs::cout().with_mut(
                                                        |__v: &mut Stream| __v.put(__tmp_613),
                                                    );
                                                    libcc2rs::cout()
                                                },
                                                {
                                                    {
                                                        std_error_code::value(LvalueRef::bind(
                                                            ec.as_pointer(),
                                                        ))
                                                    }
                                                },
                                            ) {
                                                (__tmp_612, mut __tmp_615) => {
                                                    __tmp_612.with_mut(|__v: &mut Stream| {
                                                        __v.put(__tmp_615)
                                                    });
                                                    (__tmp_612).clone()
                                                }
                                            },
                                            {
                                                {
                                                    let __v: Value<Vec<i8>> =
                                                        Rc::new(RefCell::new(
                                                            ZeroInitialization::zero_init(),
                                                        ));
                                                    {
                                                        std_error_code::message(
                                                            LvalueRef::bind(ec.as_pointer()),
                                                            __v.as_pointer(),
                                                        )
                                                    };
                                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                                }
                                            },
                                        ) {
                                            (__tmp_611, mut __tmp_616) => {
                                                __tmp_611.with_mut(|__v: &mut Stream| {
                                                    __v.put_str(&string_bytes(&__tmp_616))
                                                });
                                                (__tmp_611).clone()
                                            }
                                        },
                                        {
                                            {
                                                temporary!(
                                                    __tmp_618,
                                                    std_filesystem_path::constructor_7(
                                                        __tmp_618.as_pointer(),
                                                        Ptr::<i8>::from_string_literal(b"none"),
                                                        std_filesystem_path_format_auto_format
                                                    )
                                                );
                                                exists_148(
                                                    LvalueRef::bind(__tmp_618.as_pointer()),
                                                    LvalueRef::bind(ec.as_pointer()),
                                                )
                                            }
                                        },
                                    ) {
                                        (__tmp_610, mut __tmp_617) => {
                                            __tmp_610
                                                .with_mut(|__v: &mut Stream| __v.put(__tmp_617));
                                            (__tmp_610).clone()
                                        }
                                    },
                                    { { std_error_code::value(LvalueRef::bind(ec.as_pointer())) } },
                                ) {
                                    (__tmp_609, mut __tmp_619) => {
                                        __tmp_609.with_mut(|__v: &mut Stream| __v.put(__tmp_619));
                                        (__tmp_609).clone()
                                    }
                                },
                                {
                                    {
                                        temporary!(
                                            __tmp_621,
                                            std_filesystem_path::constructor_7(
                                                __tmp_621.as_pointer(),
                                                Ptr::<i8>::from_string_literal(b"none"),
                                                std_filesystem_path_format_auto_format
                                            )
                                        );
                                        remove_192(
                                            LvalueRef::bind(__tmp_621.as_pointer()),
                                            LvalueRef::bind(ec.as_pointer()),
                                        )
                                    }
                                },
                            ) {
                                (__tmp_608, mut __tmp_620) => {
                                    __tmp_608.with_mut(|__v: &mut Stream| __v.put(__tmp_620));
                                    (__tmp_608).clone()
                                }
                            },
                            {
                                {
                                    temporary!(
                                        __tmp_623,
                                        std_filesystem_path::constructor_7(
                                            __tmp_623.as_pointer(),
                                            Ptr::<i8>::from_string_literal(b"moved"),
                                            std_filesystem_path_format_auto_format
                                        )
                                    );
                                    remove_193(LvalueRef::bind(__tmp_623.as_pointer()))
                                }
                            },
                        ) {
                            (__tmp_607, mut __tmp_622) => {
                                __tmp_607.with_mut(|__v: &mut Stream| __v.put(__tmp_622));
                                (__tmp_607).clone()
                            }
                        },
                        {
                            {
                                temporary!(
                                    __tmp_625,
                                    std_error_condition::constructor_3_1(
                                        __tmp_625.as_pointer(),
                                        std_errc_no_such_file_or_directory
                                    )
                                );
                                operator_eq_95(
                                    LvalueRef::bind(ec.as_pointer()),
                                    LvalueRef::bind(__tmp_625.as_pointer()),
                                )
                            }
                        },
                    ) {
                        (__tmp_606, mut __tmp_624) => {
                            __tmp_606.with_mut(|__v: &mut Stream| __v.put(__tmp_624));
                            (__tmp_606).clone()
                        }
                    },
                    {
                        ({
                            std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                                __tmp_627 = Rc::new(RefCell::new({
                                    temporary!(
                                        __tmp_628,
                                        std_filesystem_path::constructor_7(
                                            __tmp_628.as_pointer(),
                                            Ptr::<i8>::from_string_literal(b"none"),
                                            std_filesystem_path_format_auto_format
                                        )
                                    );
                                    status_143(
                                        LvalueRef::bind(__tmp_628.as_pointer()),
                                        LvalueRef::bind(ec.as_pointer()),
                                    )
                                }))
                            )))
                        }) == std_filesystem_file_type_not_found
                    },
                ) {
                    (__tmp_605, mut __tmp_626) => {
                        __tmp_605.with_mut(|__v: &mut Stream| __v.put(__tmp_626));
                        (__tmp_605).clone()
                    }
                },
                { { std_error_code::value(LvalueRef::bind(ec.as_pointer())) } },
            ) {
                (__tmp_604, mut __tmp_629) => {
                    __tmp_604.with_mut(|__v: &mut Stream| __v.put(__tmp_629));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    {
        attempt_228(
            Ptr::<i8>::from_string_literal(b"size"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_630: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_630,
                            std_filesystem_path::constructor_7(
                                __tmp_630.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"none"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        file_size_156(LvalueRef::bind(__tmp_630.as_pointer()))
                    }
                };
            }),
        )
    };
    {
        attempt_229(
            Ptr::<i8>::from_string_literal(b"sizedir"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_631: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_631,
                            std_filesystem_path::constructor_7(
                                __tmp_631.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"a"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        file_size_156(LvalueRef::bind(__tmp_631.as_pointer()))
                    }
                };
            }),
        )
    };
    {
        attempt_230(
            Ptr::<i8>::from_string_literal(b"copy"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_632: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_633: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_632,
                            std_filesystem_path::constructor_7(
                                __tmp_632.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_633,
                            std_filesystem_path::constructor_7(
                                __tmp_633.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"hard"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        copy_file_220(
                            LvalueRef::bind(__tmp_632.as_pointer()),
                            LvalueRef::bind(__tmp_633.as_pointer()),
                            std_filesystem_copy_options_none,
                        )
                    }
                };
            }),
        )
    };
    {
        attempt_231(
            Ptr::<i8>::from_string_literal(b"copy2"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_634: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_635: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_634,
                            std_filesystem_path::constructor_7(
                                __tmp_634.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_635,
                            std_filesystem_path::constructor_7(
                                __tmp_635.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"a/g.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        copy_file_220(
                            LvalueRef::bind(__tmp_634.as_pointer()),
                            LvalueRef::bind(__tmp_635.as_pointer()),
                            std_filesystem_copy_options_none,
                        )
                    }
                };
            }),
        )
    };
    {
        attempt_232(
            Ptr::<i8>::from_string_literal(b"copy3"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_636: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_637: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_636,
                            std_filesystem_path::constructor_7(
                                __tmp_636.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"none"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_637,
                            std_filesystem_path::constructor_7(
                                __tmp_637.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"x"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        copy_file_220(
                            LvalueRef::bind(__tmp_636.as_pointer()),
                            LvalueRef::bind(__tmp_637.as_pointer()),
                            std_filesystem_copy_options_none,
                        )
                    }
                };
            }),
        )
    };
    {
        attempt_233(
            Ptr::<i8>::from_string_literal(b"copy4"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_638: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_639: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_638,
                            std_filesystem_path::constructor_7(
                                __tmp_638.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"a"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_639,
                            std_filesystem_path::constructor_7(
                                __tmp_639.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"x"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        copy_file_220(
                            LvalueRef::bind(__tmp_638.as_pointer()),
                            LvalueRef::bind(__tmp_639.as_pointer()),
                            std_filesystem_copy_options_none,
                        )
                    }
                };
            }),
        )
    };
    {
        attempt_234(
            Ptr::<i8>::from_string_literal(b"copydir"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_640: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_641: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_640,
                            std_filesystem_path::constructor_7(
                                __tmp_640.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"a"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_641,
                            std_filesystem_path::constructor_7(
                                __tmp_641.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        copy_223(
                            LvalueRef::bind(__tmp_640.as_pointer()),
                            LvalueRef::bind(__tmp_641.as_pointer()),
                            std_filesystem_copy_options_none,
                        )
                    }
                };
            }),
        )
    };
    {
        attempt_235(
            Ptr::<i8>::from_string_literal(b"copysame"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_642: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_643: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_642,
                            std_filesystem_path::constructor_7(
                                __tmp_642.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_643,
                            std_filesystem_path::constructor_7(
                                __tmp_643.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        copy_223(
                            LvalueRef::bind(__tmp_642.as_pointer()),
                            LvalueRef::bind(__tmp_643.as_pointer()),
                            std_filesystem_copy_options_none,
                        )
                    }
                };
            }),
        )
    };
    {
        attempt_236(
            Ptr::<i8>::from_string_literal(b"copynone"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_644: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_645: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_644,
                            std_filesystem_path::constructor_7(
                                __tmp_644.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"none"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_645,
                            std_filesystem_path::constructor_7(
                                __tmp_645.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"x"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        copy_223(
                            LvalueRef::bind(__tmp_644.as_pointer()),
                            LvalueRef::bind(__tmp_645.as_pointer()),
                            std_filesystem_copy_options_none,
                        )
                    }
                };
            }),
        )
    };
    {
        attempt_237(
            Ptr::<i8>::from_string_literal(b"copylink"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_646: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_647: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_646,
                            std_filesystem_path::constructor_7(
                                __tmp_646.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_647,
                            std_filesystem_path::constructor_7(
                                __tmp_647.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"sl"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        copy_223(
                            LvalueRef::bind(__tmp_646.as_pointer()),
                            LvalueRef::bind(__tmp_647.as_pointer()),
                            std_filesystem_copy_options_create_symlinks,
                        )
                    }
                };
            }),
        )
    };
    {
        attempt_238(
            Ptr::<i8>::from_string_literal(b"copyhard"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_648: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_649: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_648,
                            std_filesystem_path::constructor_7(
                                __tmp_648.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_649,
                            std_filesystem_path::constructor_7(
                                __tmp_649.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"hl"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        copy_223(
                            LvalueRef::bind(__tmp_648.as_pointer()),
                            LvalueRef::bind(__tmp_649.as_pointer()),
                            std_filesystem_copy_options_create_hard_links,
                        )
                    }
                };
            }),
        )
    };
    {
        attempt_239(
            Ptr::<i8>::from_string_literal(b"rename"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_650: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_651: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_650,
                            std_filesystem_path::constructor_7(
                                __tmp_650.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"none"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_651,
                            std_filesystem_path::constructor_7(
                                __tmp_651.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"x"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        rename_195(
                            LvalueRef::bind(__tmp_650.as_pointer()),
                            LvalueRef::bind(__tmp_651.as_pointer()),
                        )
                    }
                };
            }),
        )
    };
    {
        attempt_240(
            Ptr::<i8>::from_string_literal(b"rm"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_652: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_652,
                            std_filesystem_path::constructor_7(
                                __tmp_652.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"a"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        remove_193(LvalueRef::bind(__tmp_652.as_pointer()))
                    }
                };
            }),
        )
    };
    {
        attempt_241(
            Ptr::<i8>::from_string_literal(b"mkdir"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_653: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_653,
                            std_filesystem_path::constructor_7(
                                __tmp_653.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"no/such"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        create_directory_188(LvalueRef::bind(__tmp_653.as_pointer()))
                    }
                };
            }),
        )
    };
    {
        attempt_242(
            Ptr::<i8>::from_string_literal(b"mkdir2"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_654: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_654,
                            std_filesystem_path::constructor_7(
                                __tmp_654.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        create_directory_188(LvalueRef::bind(__tmp_654.as_pointer()))
                    }
                };
            }),
        )
    };
    {
        attempt_243(
            Ptr::<i8>::from_string_literal(b"mkdirs"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_655: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_655,
                            std_filesystem_path::constructor_7(
                                __tmp_655.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt/x"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        create_directories_191(LvalueRef::bind(__tmp_655.as_pointer()))
                    }
                };
            }),
        )
    };
    {
        attempt_244(
            Ptr::<i8>::from_string_literal(b"mkdirs2"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_656: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_656,
                            std_filesystem_path::constructor_7(
                                __tmp_656.as_pointer(),
                                Ptr::<i8>::from_string_literal(b""),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        create_directories_191(LvalueRef::bind(__tmp_656.as_pointer()))
                    }
                };
            }),
        )
    };
    {
        attempt_245(
            Ptr::<i8>::from_string_literal(b"mkdirs3"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_657: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_657,
                            std_filesystem_path::constructor_7(
                                __tmp_657.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        create_directories_191(LvalueRef::bind(__tmp_657.as_pointer()))
                    }
                };
            }),
        )
    };
    {
        attempt_246(
            Ptr::<i8>::from_string_literal(b"mkdirs4"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_658: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_658,
                            std_filesystem_path::constructor_7(
                                __tmp_658.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"n1/../n2/./n3/"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        create_directories_191(LvalueRef::bind(__tmp_658.as_pointer()))
                    }
                };
            }),
        )
    };
    {
        attempt_247(
            Ptr::<i8>::from_string_literal(b"iter"),
            FnPtr::<fn()>::new(|| {
                temporary!(__tmp_659: Value<std_filesystem_directory_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __range2: Ptr<std_filesystem_directory_iterator> = {
                    temporary!(__tmp_660: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(
                        __tmp_659,
                        std_filesystem_directory_iterator::constructor_2(
                            __tmp_659.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_660,
                                std_filesystem_path::constructor_7(
                                    __tmp_660.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"none"),
                                    std_filesystem_path_format_auto_format
                                )
                            ))
                        )
                    )
                };
                object!(__begin2, std_filesystem_directory_iterator, |__begin2| {
                    temporary!(__tmp_661: Value<std_filesystem_directory_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_661,
                            std_filesystem_directory_iterator::constructor_7(
                                __tmp_661.as_pointer(),
                                LvalueRef::bind((__range2).clone())
                            )
                        );
                        begin_208(
                            __begin2.clone(),
                            ParameterObject::bind(__tmp_661.as_pointer()),
                        )
                    }
                });
                object!(__end2, std_filesystem_directory_iterator, |__end2| {
                    temporary!(__tmp_662: Value<std_filesystem_directory_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_662,
                            std_filesystem_directory_iterator::constructor_7(
                                __tmp_662.as_pointer(),
                                LvalueRef::bind((__range2).clone())
                            )
                        );
                        end_209(
                            __end2.clone(),
                            ParameterObject::bind(__tmp_662.as_pointer()),
                        )
                    }
                });
                'loop_: while {
                    operator_ne_207(
                        LvalueRef::bind(__begin2.as_pointer()),
                        LvalueRef::bind(__end2.as_pointer()),
                    )
                } {
                    'for_body: {
                        let e: Ptr<std_filesystem_directory_entry> = ({
                            std_filesystem_directory_iterator::operator_deref(LvalueRef::bind(
                                __begin2.as_pointer(),
                            ))
                        })
                        .const_cast();
                    }
                    std_filesystem_directory_iterator::operator_inc_8(LvalueRef::bind(
                        __begin2.as_pointer(),
                    ));
                }
            }),
        )
    };
    {
        attempt_248(
            Ptr::<i8>::from_string_literal(b"riter"),
            FnPtr::<fn()>::new(|| {
                object!(i, std_filesystem_recursive_directory_iterator, |i| {
                    temporary!(__tmp_663: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_filesystem_recursive_directory_iterator::constructor_2(
                        i.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_663,
                            std_filesystem_path::constructor_7(
                                __tmp_663.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        )),
                    )
                });
            }),
        )
    };
    {
        attempt_249(
            Ptr::<i8>::from_string_literal(b"canon"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_665: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_664: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(__tmp_664, {
                            temporary!(
                                __tmp_665,
                                std_filesystem_path::constructor_7(
                                    __tmp_665.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"none"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            canonical_170(
                                __tmp_664.as_pointer(),
                                LvalueRef::bind(__tmp_665.as_pointer()),
                            )
                        });
                    }
                };
            }),
        )
    };
    {
        attempt_250(
            Ptr::<i8>::from_string_literal(b"cd"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_666: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_666,
                            std_filesystem_path::constructor_7(
                                __tmp_666.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"none"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        current_path_166(LvalueRef::bind(__tmp_666.as_pointer()))
                    }
                };
            }),
        )
    };
    {
        attempt_251(
            Ptr::<i8>::from_string_literal(b"abs"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_668: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_667: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(__tmp_667, {
                            temporary!(
                                __tmp_668,
                                std_filesystem_path::constructor_7(
                                    __tmp_668.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b""),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            absolute_168(
                                __tmp_667.as_pointer(),
                                LvalueRef::bind(__tmp_668.as_pointer()),
                            )
                        });
                    }
                };
            }),
        )
    };
    {
        attempt_252(
            Ptr::<i8>::from_string_literal(b"readlink"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_670: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_669: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(__tmp_669, {
                            temporary!(
                                __tmp_670,
                                std_filesystem_path::constructor_7(
                                    __tmp_670.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"f.txt"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            read_symlink_178(
                                __tmp_669.as_pointer(),
                                LvalueRef::bind(__tmp_670.as_pointer()),
                            )
                        });
                    }
                };
            }),
        )
    };
    {
        attempt_253(
            Ptr::<i8>::from_string_literal(b"empty"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_671: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_671,
                            std_filesystem_path::constructor_7(
                                __tmp_671.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"none"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        is_empty_214(LvalueRef::bind(__tmp_671.as_pointer()))
                    }
                };
            }),
        )
    };
    {
        attempt_254(
            Ptr::<i8>::from_string_literal(b"equiv"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_672: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_673: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_672,
                            std_filesystem_path::constructor_7(
                                __tmp_672.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"none"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_673,
                            std_filesystem_path::constructor_7(
                                __tmp_673.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        equivalent_176(
                            LvalueRef::bind(__tmp_672.as_pointer()),
                            LvalueRef::bind(__tmp_673.as_pointer()),
                        )
                    }
                };
            }),
        )
    };
    {
        attempt_255(
            Ptr::<i8>::from_string_literal(b"equiv2"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_674: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_675: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_674,
                            std_filesystem_path::constructor_7(
                                __tmp_674.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"none"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_675,
                            std_filesystem_path::constructor_7(
                                __tmp_675.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"none2"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        equivalent_176(
                            LvalueRef::bind(__tmp_674.as_pointer()),
                            LvalueRef::bind(__tmp_675.as_pointer()),
                        )
                    }
                };
            }),
        )
    };
    {
        attempt_256(
            Ptr::<i8>::from_string_literal(b"perm"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_676: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_676,
                            std_filesystem_path::constructor_7(
                                __tmp_676.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"none"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        permissions_199(
                            LvalueRef::bind(__tmp_676.as_pointer()),
                            std_filesystem_perms_all,
                            std_filesystem_perm_options_replace,
                        )
                    }
                };
            }),
        )
    };
    {
        attempt_257(
            Ptr::<i8>::from_string_literal(b"resize"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_677: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_677,
                            std_filesystem_path::constructor_7(
                                __tmp_677.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"none"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        resize_file_197(LvalueRef::bind(__tmp_677.as_pointer()), 3_u64)
                    }
                };
            }),
        )
    };
    {
        attempt_258(
            Ptr::<i8>::from_string_literal(b"time"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_678: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_678,
                            std_filesystem_path::constructor_7(
                                __tmp_678.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"none"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        last_write_time_160(LvalueRef::bind(__tmp_678.as_pointer()))
                    }
                };
            }),
        )
    };
    {
        attempt_259(
            Ptr::<i8>::from_string_literal(b"sym"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_679: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_680: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_679,
                            std_filesystem_path::constructor_7(
                                __tmp_679.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"x"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_680,
                            std_filesystem_path::constructor_7(
                                __tmp_680.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        create_symlink_180(
                            LvalueRef::bind(__tmp_679.as_pointer()),
                            LvalueRef::bind(__tmp_680.as_pointer()),
                        )
                    }
                };
            }),
        )
    };
    {
        attempt_260(
            Ptr::<i8>::from_string_literal(b"links"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_681: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_681,
                            std_filesystem_path::constructor_7(
                                __tmp_681.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"none"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        hard_link_count_158(LvalueRef::bind(__tmp_681.as_pointer()))
                    }
                };
            }),
        )
    };
    {
        attempt_261(
            Ptr::<i8>::from_string_literal(b"space"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_682: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_682,
                            std_filesystem_path::constructor_7(
                                __tmp_682.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"none"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        space_201(LvalueRef::bind(__tmp_682.as_pointer()))
                    }
                };
            }),
        )
    };
    {
        attempt_262(
            Ptr::<i8>::from_string_literal(b"copysym"),
            FnPtr::<fn()>::new(|| {
                {
                    temporary!(__tmp_683: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_684: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_683,
                            std_filesystem_path::constructor_7(
                                __tmp_683.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"f.txt"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_684,
                            std_filesystem_path::constructor_7(
                                __tmp_684.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"q"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        copy_symlink_185(
                            LvalueRef::bind(__tmp_683.as_pointer()),
                            LvalueRef::bind(__tmp_684.as_pointer()),
                        )
                    }
                };
            }),
        )
    };
    let mut sp: std_filesystem_space_info = {
        temporary!(__tmp_685: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_685,
                std_filesystem_path::constructor_7(
                    __tmp_685.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"/"),
                    std_filesystem_path_format_auto_format
                )
            );
            space_201(LvalueRef::bind(__tmp_685.as_pointer()))
        }
    };
    {
        {
            {
                let mut __tmp_686 = { sp.capacity >= sp.free };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_686));
            };
            {
                let mut __tmp_687 = { sp.capacity > 0_u64 };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_687));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(e, std_filesystem_directory_entry, |e| {
        temporary!(__tmp_688: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_filesystem_directory_entry::constructor_4(
            e.clone(),
            LvalueRef::bind(temporary!(
                __tmp_688,
                std_filesystem_path::constructor_7(
                    __tmp_688.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"f.txt"),
                    std_filesystem_path_format_auto_format
                )
            )),
        )
    });
    {
        temporary!(__tmp_694: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            ({
                operator_shl_111(
                    LvalueRef::bind(
                        match (
                            {
                                let mut __tmp_691 = {
                                    {
                                        std_filesystem_directory_entry::is_regular_file_29(
                                            LvalueRef::bind(e.as_pointer()),
                                        )
                                    }
                                };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_691));
                                libcc2rs::cout()
                            },
                            {
                                {
                                    std_filesystem_directory_entry::file_size_35(LvalueRef::bind(
                                        e.as_pointer(),
                                    ))
                                }
                            },
                        ) {
                            (__tmp_690, mut __tmp_692) => {
                                __tmp_690.with_mut(|__v: &mut Stream| __v.put(__tmp_692));
                                (__tmp_690).clone()
                            }
                        },
                    ),
                    LvalueRef::bind(
                        ({ std_filesystem_directory_entry::path(LvalueRef::bind(e.as_pointer())) })
                            .const_cast(),
                    ),
                )
            })
            .as_pointer(),
            {
                ({
                    std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                        __tmp_694 = Rc::new(RefCell::new({
                            std_filesystem_directory_entry::status_41(LvalueRef::bind(
                                e.as_pointer(),
                            ))
                        }))
                    )))
                }) == std_filesystem_file_type_regular
            },
        ) {
            (__tmp_689, mut __tmp_693) => {
                __tmp_689.with_mut(|__v: &mut Stream| __v.put(__tmp_693));
            }
        }
    };
    {
        temporary!(__tmp_695: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = e.as_pointer();
            temporary!(
                __tmp_695,
                std_filesystem_path::constructor_7(
                    __tmp_695.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a"),
                    std_filesystem_path_format_auto_format
                )
            );
            std_filesystem_directory_entry::assign_9(
                LvalueRef::bind(__object),
                LvalueRef::bind(__tmp_695.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_700: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_699: Value<std_filesystem_directory_entry > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_697 = {
                    {
                        std_filesystem_directory_entry::is_directory_23(LvalueRef::bind(
                            e.as_pointer(),
                        ))
                    }
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_697));
                libcc2rs::cout()
            },
            {
                libcc2rs::is_lt({
                    let __object = e.as_pointer();
                    temporary!(
                        __tmp_699,
                        std_filesystem_directory_entry::constructor_4(
                            __tmp_699.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_700,
                                std_filesystem_path::constructor_7(
                                    __tmp_700.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"link"),
                                    std_filesystem_path_format_auto_format
                                )
                            ))
                        )
                    );
                    std_filesystem_directory_entry::operator_cmp(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(__tmp_699.as_pointer()),
                    )
                })
            },
        ) {
            (__tmp_696, mut __tmp_698) => {
                __tmp_696.with_mut(|__v: &mut Stream| __v.put(__tmp_698));
            }
        }
    };
    {
        temporary!(__tmp_701: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = e.as_pointer();
            temporary!(
                __tmp_701,
                std_filesystem_path::constructor_7(
                    __tmp_701.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"link"),
                    std_filesystem_path_format_auto_format
                )
            );
            std_filesystem_directory_entry::replace_filename_11(
                LvalueRef::bind(__object),
                LvalueRef::bind(__tmp_701.as_pointer()),
            )
        }
    };
    {
        {
            let mut __tmp_702 = {
                { std_filesystem_directory_entry::is_symlink_33(LvalueRef::bind(e.as_pointer())) }
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_702));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(it, std_filesystem_recursive_directory_iterator, |it| {
        temporary!(__tmp_703: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_filesystem_recursive_directory_iterator::constructor_2(
            it.clone(),
            LvalueRef::bind(temporary!(
                __tmp_703,
                std_filesystem_path::constructor_7(
                    __tmp_703.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a"),
                    std_filesystem_path_format_auto_format
                )
            )),
        )
    });
    'loop_: while {
        temporary!(__tmp_704: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_705: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(__tmp_704, {
                std_filesystem_path::filename(
                    LvalueRef::bind(
                        ({
                            std_filesystem_directory_entry::path(LvalueRef::bind({
                                std_filesystem_recursive_directory_iterator::operator_arrow(
                                    LvalueRef::bind(it.as_pointer()),
                                )
                            }))
                        })
                        .const_cast(),
                    ),
                    __tmp_704.as_pointer(),
                )
            });
            temporary!(
                __tmp_705,
                std_filesystem_path::constructor_7(
                    __tmp_705.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"z"),
                    std_filesystem_path_format_auto_format
                )
            );
            operator_eq_109(
                LvalueRef::bind(__tmp_704.as_pointer()),
                LvalueRef::bind(__tmp_705.as_pointer()),
            )
        })) && (({
            std_filesystem_recursive_directory_iterator::depth(LvalueRef::bind(it.as_pointer()))
        }) == 0)
    } {
        std_filesystem_recursive_directory_iterator::operator_inc_12(LvalueRef::bind(
            it.as_pointer(),
        ));
    }
    ({ std_filesystem_recursive_directory_iterator::pop_16(LvalueRef::bind(it.as_pointer())) });
    {
        temporary!(__tmp_707: Value<std_filesystem_recursive_directory_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_706 = {
                    ({
                        temporary!(
                            __tmp_707 = Rc::new(RefCell::new(
                                <std_filesystem_recursive_directory_iterator>::default()
                            ))
                        );
                        operator_eq_211(
                            LvalueRef::bind(it.as_pointer()),
                            LvalueRef::bind(__tmp_707.as_pointer()),
                        )
                    }) || (({
                        std_filesystem_recursive_directory_iterator::depth(LvalueRef::bind(
                            it.as_pointer(),
                        ))
                    }) == 0)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_706));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    let f: Value<Stream> = Rc::new(RefCell::new(Stream::closed()));
    let _dtor_f = DestroyGuard::new(&f);
    {
        temporary!(__tmp_709: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_708: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_708, {
                temporary!(
                    __tmp_709,
                    std_filesystem_path::constructor_7(
                        __tmp_709.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"f.txt"),
                        std_filesystem_path_format_auto_format
                    )
                );
                operator_div_108(
                    __tmp_708.as_pointer(),
                    LvalueRef::bind(root.as_pointer()),
                    LvalueRef::bind(__tmp_709.as_pointer()),
                )
            });
            basic_fstream_open_264(
                LvalueRef::bind(f.as_pointer()),
                LvalueRef::bind(__tmp_708.as_pointer()),
                Stream::IN,
            )
        }
    };
    let w: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_w = DestroyGuard::new(&w);
    {
        (*f.borrow_mut()).extract_string(&mut (*w.borrow_mut()));
    };
    {
        {
            libcc2rs::cout()
                .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&(*w.borrow()))));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    (*f.borrow_mut()).close();
    {
        temporary!(__tmp_710: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_710,
                std_filesystem_path::constructor_7(
                    __tmp_710.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"/"),
                    std_filesystem_path_format_auto_format
                )
            );
            current_path_166(LvalueRef::bind(__tmp_710.as_pointer()))
        }
    };
    {
        match (
            match (
                {
                    let mut __tmp_713 = { { remove_all_216(LvalueRef::bind(root.as_pointer())) } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_713));
                    libcc2rs::cout()
                },
                { { remove_all_216(LvalueRef::bind(root.as_pointer())) } },
            ) {
                (__tmp_712, mut __tmp_714) => {
                    __tmp_712.with_mut(|__v: &mut Stream| __v.put(__tmp_714));
                    (__tmp_712).clone()
                }
            },
            { { exists_147(LvalueRef::bind(root.as_pointer())) } },
        ) {
            (__tmp_711, mut __tmp_715) => {
                __tmp_711.with_mut(|__v: &mut Stream| __v.put(__tmp_715));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
}
pub fn throwing___throw_length_error_76(mut what: Ptr<i8>) {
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
pub fn throwing___throw_out_of_range_51(mut what: Ptr<i8>) {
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
pub fn throwing___throw_bad_alloc_265() {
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
pub fn throwing___throw_bad_array_new_length_266() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_array_new_length as ZeroInitialization>::zero_init());
            std_bad_array_new_length::constructor_1(__p.clone());
            __p
        },
        "std::bad_array_new_length",
        [
            ("St20bad_array_new_length", |__p| Box::new(__p)),
            ("St9bad_alloc", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn checked_array_size_75(mut n: usize) -> usize {
    if n > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize) {
        {
            throwing___throw_bad_array_new_length_266()
        };
    }
    if ((n as u64).wrapping_mul(::std::mem::size_of::<i32>() as u64) >> 47) != 0_u64 {
        {
            throwing___throw_bad_alloc_265()
        };
    }
    return n;
}
pub fn checked_array_size_80(mut n: usize) -> usize {
    if n > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<u16>() as u64) as usize) {
        {
            throwing___throw_bad_array_new_length_266()
        };
    }
    if ((n as u64).wrapping_mul(::std::mem::size_of::<u16>() as u64) >> 47) != 0_u64 {
        {
            throwing___throw_bad_alloc_265()
        };
    }
    return n;
}
pub fn checked_array_size_84(mut n: usize) -> usize {
    if n > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<u32>() as u64) as usize) {
        {
            throwing___throw_bad_array_new_length_266()
        };
    }
    if ((n as u64).wrapping_mul(::std::mem::size_of::<u32>() as u64) >> 47) != 0_u64 {
        {
            throwing___throw_bad_alloc_265()
        };
    }
    return n;
}
pub fn checked_array_size_88(mut n: usize) -> usize {
    if n > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<u8>() as u64) as usize) {
        {
            throwing___throw_bad_array_new_length_266()
        };
    }
    if ((n as u64).wrapping_mul(::std::mem::size_of::<u8>() as u64) >> 47) != 0_u64 {
        {
            throwing___throw_bad_alloc_265()
        };
    }
    return n;
}
pub fn basic_ifstream_construct_227(
    __return: Ptr<Stream>,
    path: LvalueRef<Const<std_filesystem_path>>,
    mut mode: i32,
) {
    let path = path.const_cast();
    __return.write(
        ({ std_filesystem_path::c_str(LvalueRef::bind((path).clone())) })
            .with_c_bytes(|__path| Stream::from_file(__path, (mode) | Stream::IN)),
    );
    return;
}
pub fn basic_ofstream_construct_225(
    __return: Ptr<Stream>,
    path: LvalueRef<Const<std_filesystem_path>>,
    mut mode: i32,
) {
    let path = path.const_cast();
    __return.write(
        ({ std_filesystem_path::c_str(LvalueRef::bind((path).clone())) })
            .with_c_bytes(|__path| Stream::from_file(__path, (mode) | Stream::OUT)),
    );
    return;
}
pub fn basic_fstream_open_264(
    stream: LvalueRef<Stream>,
    path: LvalueRef<Const<std_filesystem_path>>,
    mut mode: i32,
) {
    let stream = stream.as_pointer();
    let path = path.const_cast();
    {
        let mut __tmp_716 = { { std_filesystem_path::c_str(LvalueRef::bind((path).clone())) } };
        let __path = (__tmp_716).to_c_u8_bytes();
        stream.with_mut(|__v: &mut Stream| __v.open(&__path, mode))
    };
}
pub fn basic_string_construct_113(
    __return: Ptr<Vec<i8>>,
    mut first: Ptr<u8>,
    mut last: Ptr<u8>,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let _a2 = _a2.const_cast();
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while { (first).clone() } != { (last).clone() } {
        'for_body: {
            {
                let mut __tmp_717 = { (first.read()) as i8 };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_717);
                    (*__b0).push(0)
                })
            };
        }
        first.prefix_inc();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_swap_116(self_: LvalueRef<Vec<i8>>, other: LvalueRef<Vec<i8>>) {
    let self_ = self_.as_pointer();
    let other = other.as_pointer();
    swap(
        ((self_).clone()).bind_lvalue(),
        ((other).clone()).bind_lvalue(),
    );
}
pub fn basic_string_construct_112(
    __return: Ptr<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let view = view.const_cast();
    let _a1 = _a1.const_cast();
    __return.write({
        let mut __tmp_718 = {
            {
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __tmp_719 = {
            {
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __v = Vec::with_capacity((__tmp_719) + 1);
        (__tmp_718).with_slice(__tmp_719, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_operator_PlusEqual_114(
    self_: LvalueRef<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let view = view.const_cast();
    return LvalueRef::bind({
        let mut __tmp_720 = {
            {
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __tmp_721 = {
            {
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let __s = (__tmp_720).with_slice(__tmp_721, |__s| __s.to_vec());
        self_.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        (self_).clone()
    });
}
pub fn char_traits_eq_53(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_eq_58(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_eq_61(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
pub fn char_traits_eq_74(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
pub fn char_traits_lt_52(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { ((a.read()) as u8) as i32 } < { ((b.read()) as u8) as i32 };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_lt_55(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { a.read() } < { b.read() };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_lt_57(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { (a.read()) as i32 } < { (b.read()) as i32 };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_lt_60(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { a.read() } < { b.read() };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_lt_63(a: LvalueRef<Const<u8>>, b: LvalueRef<Const<u8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { (a.read()) as i32 } < { (b.read()) as i32 };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn check_position_267(self_: LvalueRef<Const<Vec<i8>>>, mut pos: usize, mut name: Ptr<i8>) {
    let self_ = self_.const_cast();
    if ({ pos } > { (*self_.upgrade().deref()).len() - 1 }) {
        {
            temporary!(__tmp_723: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_724: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_722: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                throwing___throw_out_of_range_51(
                    temporary!(
                        __tmp_722 = Rc::new(RefCell::new({
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = {
                                        let mut __s = {
                                            let mut __tmp2 = {
                                                let mut __tmp2 = {
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(
                                                            b"basic_string::",
                                                        ))
                                                        .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                };
                                                __tmp2.pop();
                                                (name).with_c_str(|__s| {
                                                    __tmp2.extend_from_slice(__s)
                                                });
                                                __tmp2.push(0);
                                                __tmp2
                                            };
                                            __tmp2.pop();
                                            (Ptr::<i8>::from_string_literal(b": __pos (which is "))
                                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                            __tmp2.push(0);
                                            __tmp2
                                        };
                                        __s.append_chars(
                                            (*temporary!(
                                                __tmp_723 = Rc::new(RefCell::new(
                                                    u64::format_into(
                                                        pos as u64,
                                                        &mut std::fmt::NumBuffer::new()
                                                    )
                                                    .bytes()
                                                    .map(|__b| __b as i8)
                                                    .chain([0])
                                                    .collect::<Vec<_>>()
                                                ))
                                            )
                                            .upgrade()
                                            .deref())
                                            .chars(),
                                        );
                                        __s
                                    };
                                    __tmp2.pop();
                                    (Ptr::<i8>::from_string_literal(
                                        b") > this->size() (which is ",
                                    ))
                                    .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars(
                                    (*temporary!(
                                        __tmp_724 = Rc::new(RefCell::new(
                                            u64::format_into(
                                                { ((*self_.upgrade().deref()).len() - 1) as u64 },
                                                &mut std::fmt::NumBuffer::new()
                                            )
                                            .bytes()
                                            .map(|__b| __b as i8)
                                            .chain([0])
                                            .collect::<Vec<_>>()
                                        ))
                                    )
                                    .upgrade()
                                    .deref())
                                    .chars(),
                                );
                                __s
                            };
                            __tmp2.pop();
                            (Ptr::<i8>::from_string_literal(b")"))
                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                            __tmp2.push(0);
                            __tmp2
                        }))
                    )
                    .decay(),
                )
            }
        };
    }
}
pub fn throwing_basic_string_substr_117(
    __return: Ptr<Vec<i8>>,
    self_: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    mut n: usize,
) {
    let self_ = self_.const_cast();
    {
        check_position_267(
            LvalueRef::bind((self_).clone()),
            pos,
            Ptr::<i8>::from_string_literal(b"substr"),
        )
    };
    __return.write({
        let mut __tmp1 = (*self_.upgrade().deref())[(pos)
            ..::std::cmp::min(
                (pos).saturating_add(n),
                (*self_.upgrade().deref()).len().saturating_sub(1),
            )]
            .to_vec();
        __tmp1.push(0);
        __tmp1
    });
    return;
}
pub fn throwing_basic_string_erase_115(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut n: usize,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    {
        check_position_267(
            LvalueRef::bind((self_).clone()),
            pos,
            Ptr::<i8>::from_string_literal(b"erase"),
        )
    };
    return LvalueRef::bind({
        self_.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(pos, n, &[]));
        (self_).clone()
    });
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_filesystem_path {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_shared_ptr_std_filesystem___cpp2rust_directory_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_10(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_filesystem_path {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_filesystem_path::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_12(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_std_filesystem_filesystem_error___state_ {}
libcc2rs::foreign_struct!(std_is_array_std_filesystem_filesystem_error___state_);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_std_filesystem___cpp2rust_directory_ {}
libcc2rs::foreign_struct!(std_is_array_std_filesystem___cpp2rust_directory_);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_std_filesystem___cpp2rust_directory_stack_ {}
libcc2rs::foreign_struct!(std_is_array_std_filesystem___cpp2rust_directory_stack_);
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
impl CopyAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_const_std_filesystem_filesystem_error___state_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_filesystem_filesystem_error___state_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_filesystem_filesystem_error___state_::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = num_1.with(|_| ());
    let _ = den_3.with(|_| ());
    let _ = num_5.with(|_| ());
    let _ = den_6.with(|_| ());
    let _ = num_7.with(|_| ());
    let _ = den_8.with(|_| ());
    let _ = num_9.with(|_| ());
    let _ = den_10.with(|_| ());
    let _ = num_11.with(|_| ());
    let _ = den_12.with(|_| ());
    let _ = num_13.with(|_| ());
    let _ = den_14.with(|_| ());
    let _ = num_15.with(|_| ());
    let _ = den_16.with(|_| ());
    let _ = __is_ratio_v_17.with(|_| ());
    let _ = __is_ratio_v_18.with(|_| ());
    let _ = __is_ratio_v_19.with(|_| ());
    let _ = __is_ratio_v_20.with(|_| ());
    let _ = __is_ratio_v_21.with(|_| ());
    let _ = __is_ratio_v_22.with(|_| ());
    let _ = __is_ratio_v_23.with(|_| ());
    let _ = __is_ratio_v_24.with(|_| ());
    let _ = __is_ratio_v_25.with(|_| ());
    let _ = __is_ratio_v_26.with(|_| ());
    let _ = __is_ratio_v_27.with(|_| ());
    let _ = __is_ratio_v_28.with(|_| ());
    let _ = __is_ratio_v_29.with(|_| ());
    let _ = is_steady_48.with(|_| ());
    let _ = is_steady_49.with(|_| ());
    let _ = npos_50.with(|_| ());
    let _ = npos_71.with(|_| ());
    let _ = npos_77.with(|_| ());
    let _ = npos_81.with(|_| ());
    let _ = npos_85.with(|_| ());
    let _ = preferred_separator_107.with(|_| ());
}
