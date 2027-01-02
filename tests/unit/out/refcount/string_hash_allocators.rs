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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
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
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = _a0.const_cast();
        std_bad_alloc::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = _a0.as_pointer();
        std_bad_alloc::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<i8>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_basic_string_char__ {}
impl std_equal_to_std_basic_string_char__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return (&(*a.upgrade().deref())) == (&(*b.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___
{}
impl std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
        b: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { operator_eq_0(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___
{}
impl std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
        b: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { operator_eq_1(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{}
impl
    std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
        b: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { operator_eq_2(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___
{}
impl std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ { pub fn operator_call ( this: LvalueRef<Const<Self>> , a: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>, b: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>, ) -> bool { let this = this.const_cast(); let a = a.const_cast(); let b = b.const_cast(); return   { operator_eq_3 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char___ {}
impl std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__>>,
        b: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { operator_eq_4(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ {}
impl std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>,
        b: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { operator_eq_5(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_using_allocator_char_ {}
impl std___cpp2rust_using_allocator_char_ {
    pub fn make_1_class_std_pmr_polymorphic_allocator_char_(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) -> i8 {
        let allocator = allocator.const_cast();
        {
            return 0_i8;
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_using_allocator_wchar_t_ {}
impl std___cpp2rust_using_allocator_wchar_t_ {
    pub fn make_1_class_std_pmr_polymorphic_allocator_wchar_t_(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_wchar_t_>>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        {
            return 0_i32;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<std___cpp2rust_hash_node_std_basic_string_char__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_hash_node_std_basic_string_char__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_hash_node_std_basic_string_char__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_8 ( allocator: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> >>, args: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_9 ( allocator: LvalueRef<Const<CxxAllocator<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__> >>, args: LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_10 ( allocator: LvalueRef<Const<CxxAllocator<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> >>, args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_11 ( allocator: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >>, args: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_12(
    allocator: LvalueRef<
        Const<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    >,
    args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__>>,
) -> Ptr<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_13(
    allocator: LvalueRef<
        Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>,
    >,
    args: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>,
) -> Ptr<
    std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___,
> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_14(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Vec<i8>>,
) -> Ptr<std___cpp2rust_hash_node_std_basic_string_char__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_hash_node_std_basic_string_char__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_hash_node_std_basic_string_char__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_15(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: RvalueRef<Vec<i8>>,
) -> Ptr<std___cpp2rust_hash_node_std_basic_string_char__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_hash_node_std_basic_string_char__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_hash_node_std_basic_string_char__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_16 ( allocator: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> >>, args: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_17 ( allocator: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> >>, args: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_18 ( allocator: LvalueRef<Const<CxxAllocator<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__> >>, args: LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_19 ( allocator: LvalueRef<Const<CxxAllocator<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__> >>, args: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_20 ( allocator: LvalueRef<Const<CxxAllocator<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> >>, args: LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_21 ( allocator: LvalueRef<Const<CxxAllocator<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> >>, args: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_22 ( allocator: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >>, args: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_23 ( allocator: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >>, args: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_24(
    allocator: LvalueRef<
        Const<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    >,
    args: LvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__>,
) -> Ptr<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_25(
    allocator: LvalueRef<
        Const<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    >,
    args: RvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__>,
) -> Ptr<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_26(
    allocator: LvalueRef<
        Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>,
    >,
    args: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
) -> Ptr<
    std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___,
> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_27(
    allocator: LvalueRef<
        Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>,
    >,
    args: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
) -> Ptr<
    std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___,
> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_28(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_basic_string_char__>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_29(
    allocator: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
    mut object : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_30(
    allocator: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            >,
        >,
    >,
    mut object : Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_31(
    allocator: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    >,
    mut object : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_32(
    allocator: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >>,
    mut object : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_33(
    allocator: LvalueRef<
        Const<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    >,
    mut object: Ptr<
        std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___,
    >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_34(
    allocator: LvalueRef<
        Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>,
    >,
    mut object : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_copied_35(
    __return: Ptr<CxxAllocator<i32>>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_36(
    __return: Ptr<CxxAllocator<u16>>,
    allocator: LvalueRef<Const<CxxAllocator<u16>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_37(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> std_pmr_polymorphic_allocator_char_ {
    let allocator = allocator.const_cast();
    {
        return {
            let __v: Value<std_pmr_polymorphic_allocator_char_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <std_pmr_polymorphic_allocator_char_  as AllocatorTraits>::select_on_container_copy_construction( __v.as_pointer() , ((allocator ).clone()).bind_lvalue_const()) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_38(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_wchar_t_>>,
) -> std_pmr_polymorphic_allocator_wchar_t_ {
    let allocator = allocator.const_cast();
    {
        return {
            let __v: Value<std_pmr_polymorphic_allocator_wchar_t_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <std_pmr_polymorphic_allocator_wchar_t_  as AllocatorTraits>::select_on_container_copy_construction( __v.as_pointer() , ((allocator ).clone()).bind_lvalue_const()) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_39(allocator: LvalueRef<Const<Simple_char_>>) -> Simple_char_ {
    let allocator = allocator.const_cast();
    {
        return {
            let __v: Value<Simple_char_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <Simple_char_ as AllocatorTraits>::select_on_container_copy_construction(
                __v.as_pointer(),
                ((allocator).clone()).bind_lvalue_const(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_40(allocator: LvalueRef<Const<Simple_wchar_t_>>) -> Simple_wchar_t_ {
    let allocator = allocator.const_cast();
    {
        return {
            let __v: Value<Simple_wchar_t_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <Simple_wchar_t_ as AllocatorTraits>::select_on_container_copy_construction(
                __v.as_pointer(),
                ((allocator).clone()).bind_lvalue_const(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_41(
    __return: Ptr<CxxAllocator<Vec<i8>>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_42(
    __return: Ptr<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    allocator: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_43(
    __return: Ptr<
        CxxAllocator<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    >,
    allocator: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            >,
        >,
    >,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_44(
    __return: Ptr<
        CxxAllocator<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    >,
    allocator: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    >,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_45(
    __return: Ptr< CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >,
    allocator: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_46(
    __return: Ptr<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    allocator: LvalueRef<
        Const<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    >,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_47(
    __return: Ptr<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
    >,
    allocator: LvalueRef<
        Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>,
    >,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_48(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_49(
    a: LvalueRef<Const<CxxAllocator<u16>>>,
    b: LvalueRef<Const<CxxAllocator<u16>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_50(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { operator_eq_51(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_52(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_wchar_t_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_wchar_t_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { operator_eq_53(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_54(
    a: LvalueRef<Const<Simple_char_>>,
    b: LvalueRef<Const<Simple_char_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_55(
    a: LvalueRef<Const<Simple_wchar_t_>>,
    b: LvalueRef<Const<Simple_wchar_t_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_56(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_57(
    a: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_58(
    a: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            >,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            >,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_59(
    a: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_60(
    a: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >>,
    b: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_61(
    a: LvalueRef<Const<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>>,
    b: LvalueRef<Const<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_62(
    a: LvalueRef<
        Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>,
    >,
    b: LvalueRef<
        Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_63(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_64(
    a: LvalueRef<Const<CxxAllocator<u16>>>,
    b: LvalueRef<Const<CxxAllocator<u16>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_65(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return {
            __cpp2rust_same_allocator_50(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_66(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_wchar_t_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_wchar_t_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return {
            __cpp2rust_same_allocator_52(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_67(
    a: LvalueRef<Const<Simple_char_>>,
    b: LvalueRef<Const<Simple_char_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return {
            __cpp2rust_same_allocator_54(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_68(
    a: LvalueRef<Const<Simple_wchar_t_>>,
    b: LvalueRef<Const<Simple_wchar_t_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return {
            __cpp2rust_same_allocator_55(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_69(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_70(
    a: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_71(
    a: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            >,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            >,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_72(
    a: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_73(
    a: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >>,
    b: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_74(
    a: LvalueRef<Const<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>>,
    b: LvalueRef<Const<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_75(
    a: LvalueRef<
        Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>,
    >,
    b: LvalueRef<
        Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_76(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_77(
    allocator: LvalueRef<CxxAllocator<u16>>,
    other: LvalueRef<CxxAllocator<u16>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_78(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    other: LvalueRef<std_pmr_polymorphic_allocator_char_>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_79(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_wchar_t_>,
    other: LvalueRef<std_pmr_polymorphic_allocator_wchar_t_>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_80(
    allocator: LvalueRef<Simple_char_>,
    other: LvalueRef<Simple_char_>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_81(
    allocator: LvalueRef<Simple_wchar_t_>,
    other: LvalueRef<Simple_wchar_t_>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_82(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<CxxAllocator<Vec<i8>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_83(
    allocator: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    other: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_84(
    allocator: LvalueRef<
        CxxAllocator<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    >,
    other: LvalueRef<
        CxxAllocator<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_85(
    allocator: LvalueRef<
        CxxAllocator<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    >,
    other: LvalueRef<
        CxxAllocator<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_86(
    allocator: LvalueRef<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >,
    other: LvalueRef<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_87(
    allocator: LvalueRef<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    other: LvalueRef<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_88(
    allocator: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
    >,
    other: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_89(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_replaces_allocator_90(
    a: LvalueRef<Const<CxxAllocator<u16>>>,
    b: LvalueRef<Const<CxxAllocator<u16>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_replaces_allocator_91(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_replaces_allocator_92(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_wchar_t_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_wchar_t_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_replaces_allocator_93(
    a: LvalueRef<Const<Simple_char_>>,
    b: LvalueRef<Const<Simple_char_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_replaces_allocator_94(
    a: LvalueRef<Const<Simple_wchar_t_>>,
    b: LvalueRef<Const<Simple_wchar_t_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copy_allocator_95(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_96(
    allocator: LvalueRef<CxxAllocator<u16>>,
    other: LvalueRef<Const<CxxAllocator<u16>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_97(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    other: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_98(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_wchar_t_>,
    other: LvalueRef<Const<std_pmr_polymorphic_allocator_wchar_t_>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_99(
    allocator: LvalueRef<Simple_char_>,
    other: LvalueRef<Const<Simple_char_>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_100(
    allocator: LvalueRef<Simple_wchar_t_>,
    other: LvalueRef<Const<Simple_wchar_t_>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_101(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_102(
    allocator: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    other: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_103(
    allocator: LvalueRef<
        CxxAllocator<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    >,
    other: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            >,
        >,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_104(
    allocator: LvalueRef<
        CxxAllocator<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    >,
    other: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_105(
    allocator: LvalueRef<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >,
    other: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_106(
    allocator: LvalueRef<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    other: LvalueRef<
        Const<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_107(
    allocator: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
    >,
    other: LvalueRef<
        Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>,
    >,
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
pub struct std_hash_std_basic_string_char__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
}
impl std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    pub fn operator_call_1_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> usize {
        let this = this.const_cast();
        let chars = chars.const_cast();
        let self_: Ptr<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        > = (chars).clone();
        return {
            temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            StringHash::hash( &(*temporary!(__tmp_0 = Rc::new(RefCell::new({ let mut __tmp_1 = { ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((self_ ).clone()) , ) } ) .reinterpret_cast::<i8>()  };let mut __tmp_2 = {   (   ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind((self_ ).clone()) , ) } ) as u64   ) . wrapping_mul (   ::std::mem::size_of::<i32>() as u64   ) as usize    }; let mut __v = Vec::with_capacity((__tmp_2 ) + 1); (__tmp_1 ).with_slice( __tmp_2  , |__s| __v.extend_from_slice(__s)); __v.push(0); __v } ))) .upgrade().deref())  )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___
{}
impl std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ {
    pub fn operator_call_1_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> usize {
        let this = this.const_cast();
        let chars = chars.const_cast();
        let self_: Ptr<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        > = (chars).clone();
        return {
            temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            StringHash::hash( &(*temporary!(__tmp_3 = Rc::new(RefCell::new({ let mut __tmp_4 = { ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind((self_ ).clone()) , ) } ) .reinterpret_cast::<i8>()  };let mut __tmp_5 = {   (   ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::size ( LvalueRef::bind((self_ ).clone()) , ) } ) as u64   ) . wrapping_mul (   ::std::mem::size_of::<u16>() as u64   ) as usize    }; let mut __v = Vec::with_capacity((__tmp_5 ) + 1); (__tmp_4 ).with_slice( __tmp_5  , |__s| __v.extend_from_slice(__s)); __v.push(0); __v } ))) .upgrade().deref())  )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{}
impl std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {
    pub fn operator_call_1_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    ) -> usize {
        let this = this.const_cast();
        let chars = chars.const_cast();
        let self_: Ptr<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        > = (chars).clone();
        return {
            temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            StringHash::hash( &(*temporary!(__tmp_6 = Rc::new(RefCell::new({ let mut __tmp_7 = { ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind((self_ ).clone()) , ) } ) .reinterpret_cast::<i8>()  };let mut __tmp_8 = {   (   ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::size ( LvalueRef::bind((self_ ).clone()) , ) } ) as u64   ) . wrapping_mul (   ::std::mem::size_of::<i8>() as u64   ) as usize    }; let mut __v = Vec::with_capacity((__tmp_8 ) + 1); (__tmp_7 ).with_slice( __tmp_8  , |__s| __v.extend_from_slice(__s)); __v.push(0); __v } ))) .upgrade().deref())  )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___
{}
impl std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ { pub fn operator_call_1_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , chars: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>, ) -> usize { let this = this.const_cast(); let chars = chars.const_cast(); let self_ : Ptr< std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ > = (chars ).clone() ;
;
;
return { temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));StringHash::hash( &(*temporary!(__tmp_9 = Rc::new(RefCell::new({ let mut __tmp_10 = { ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::data_113 ( LvalueRef::bind((self_ ).clone()) , ) } ) .reinterpret_cast::<i8>()  };let mut __tmp_11 = {   (   ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::size ( LvalueRef::bind((self_ ).clone()) , ) } ) as u64   ) . wrapping_mul (   ::std::mem::size_of::<i32>() as u64   ) as usize    }; let mut __v = Vec::with_capacity((__tmp_11 ) + 1); (__tmp_10 ).with_slice( __tmp_11  , |__s| __v.extend_from_slice(__s)); __v.push(0); __v } ))) .upgrade().deref())  ) } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char__std_char_traits_char___Simple_char___ {}
impl std_hash_std_basic_string_char__std_char_traits_char___Simple_char___ {
    pub fn operator_call_1_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    ) -> usize {
        let this = this.const_cast();
        let chars = chars.const_cast();
        let self_: Ptr<std_basic_string_char__std_char_traits_char___Simple_char__> =
            (chars).clone();
        return {
            temporary!(__tmp_12: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            StringHash::hash( &(*temporary!(__tmp_12 = Rc::new(RefCell::new({ let mut __tmp_13 = { ( { std_basic_string_char__std_char_traits_char___Simple_char__::data_113 ( LvalueRef::bind((self_ ).clone()) , ) } ) .reinterpret_cast::<i8>()  };let mut __tmp_14 = {   (   ( { std_basic_string_char__std_char_traits_char___Simple_char__::size ( LvalueRef::bind((self_ ).clone()) , ) } ) as u64   ) . wrapping_mul (   ::std::mem::size_of::<i8>() as u64   ) as usize    }; let mut __v = Vec::with_capacity((__tmp_14 ) + 1); (__tmp_13 ).with_slice( __tmp_14  , |__s| __v.extend_from_slice(__s)); __v.push(0); __v } ))) .upgrade().deref())  )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ {}
impl std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ {
    pub fn operator_call_1_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
        >,
    ) -> usize {
        let this = this.const_cast();
        let chars = chars.const_cast();
        let self_: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> =
            (chars).clone();
        return {
            temporary!(__tmp_15: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            StringHash::hash( &(*temporary!(__tmp_15 = Rc::new(RefCell::new({ let mut __tmp_16 = { ( { std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::data_113 ( LvalueRef::bind((self_ ).clone()) , ) } ) .reinterpret_cast::<i8>()  };let mut __tmp_17 = {   (   ( { std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::size ( LvalueRef::bind((self_ ).clone()) , ) } ) as u64   ) . wrapping_mul (   ::std::mem::size_of::<i32>() as u64   ) as usize    }; let mut __v = Vec::with_capacity((__tmp_17 ) + 1); (__tmp_16 ).with_slice( __tmp_17  , |__s| __v.extend_from_slice(__s)); __v.push(0); __v } ))) .upgrade().deref())  )
        };
    }
}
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
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i32>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
thread_local!(
    pub static npos_111: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_eq_0(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ field!(a, size_).read() } == { field!(b, size_).read() })
        && (({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_147(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        }) == 0);
}
pub type anon_112 = usize;
pub const anon_112___local: anon_112 = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) {
        let other = other.const_cast();
        {
            temporary!(__tmp_18: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(this.clone(), LvalueRef::bind(temporary!(__tmp_18,   { __cpp2rust_copied_35 ( __tmp_18.as_pointer() , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ) ))
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , )
                },
                field!(other, size_).read(),
            )
        };
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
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
        return if field!(this, capacity_).read() > (anon_112___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_112___local as usize
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        };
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
    pub fn assign_72(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(if this == (other) {
            (this).clone()
        } else {
            (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer()
        });
    }
    pub fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            if {
                __cpp2rust_takes_memory_63(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
                };
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release ( LvalueRef::bind(this.clone()) , )
                };
                {
                    __cpp2rust_move_allocator_76(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            } else {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , )
                };
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::clear ( LvalueRef::bind((other ).clone()) , )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_74(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this.clone()) , 0_usize , field!(this , size_).read() , chars , n , ) }   ).as_pointer() ) ;
    }
    pub fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::erase"),
            )
        };
        n = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if n != 0_usize {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    field!(this, data_).cloned().offset((pos) as isize),
                    field!(this, data_)
                        .cloned()
                        .offset((pos) as isize)
                        .offset((n) as isize),
                    ((field!(this, size_).read()).wrapping_sub(pos)).wrapping_sub(n),
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_sub ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<i32>,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::replace"),
            )
        };
        n = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if chars_n == 0_usize {
            return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase ( LvalueRef::bind(this.clone()) , pos , n , ) }   ).as_pointer() ) ;
        }
        let mut size: usize = ((field!(this, size_).read()).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if size > field!(this, capacity_).read() {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , size , )
            }
        } else {
            field!(this, capacity_).read()
        };
        let mut replaced: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (replaced).clone(),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this.clone()) , )
                },
                pos,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                replaced.offset((pos) as isize),
                (chars).clone(),
                chars_n,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy ( replaced . offset ( ( pos ) as isize ) . offset ( ( chars_n ) as isize ) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( field!(this , size_).read() ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this.clone()),
                size,
            )
        };
        return LvalueRef::bind((this).clone());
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
    pub fn data_114(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__compare(
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                },
                field!(this, size_).read(),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , )
                },
                field!(other, size_).read(),
            )
        };
    }
    fn __length(mut chars: Ptr<i32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_19: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_19 = Rc::new(RefCell::new(0_i32)));
                char_traits_eq_113(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_19.as_pointer()),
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
    fn __compare(mut a: Ptr<i32>, mut a_n: usize, mut b: Ptr<i32>, mut b_n: usize) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < a_n) && (i < b_n) {
                'for_body: {
                    if {
                        char_traits_lt_114(
                            LvalueRef::bind(a.offset((i) as isize)),
                            LvalueRef::bind(b.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_114(
                            LvalueRef::bind(b.offset((i) as isize)),
                            LvalueRef::bind(a.offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if a_n < b_n {
            -1_i32
        } else {
            if a_n > b_n { 1 } else { 0 }
        };
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if pos > field!(this, size_).read() {
            std::process::abort();
        }
    }
    fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.const_cast();
        return if n < (field!(this, size_).read()).wrapping_sub(pos) {
            n
        } else {
            (field!(this, size_).read()).wrapping_sub(pos)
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
                (0..(n).wrapping_add(1_usize))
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
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_48(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            field!(this, data_).write(field!(other, data_).cloned());
            field!(this, size_).write(field!(other, size_).read());
            field!(this, capacity_).write(field!(other, capacity_).read());
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release ( LvalueRef::bind((other ).clone()) , )
            };
        } else {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::clear(
                    LvalueRef::bind((other).clone()),
                )
            };
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            std::process::abort();
        }
        return if (n < (2_usize).wrapping_mul({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this.clone()),
            )
        })) && (n > (anon_112___local as usize))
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
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_89(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
                };
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release ( LvalueRef::bind(this.clone()) , )
                };
            }
            ({
                __cpp2rust_copy_allocator_95(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
        }
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_72 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ).as_pointer() ) ;
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_73 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (other ).clone() ) , ) }   ).as_pointer() ) ;
    }
}
thread_local!(
    pub static npos_115: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_eq_3(
    a: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>,
    b: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ field!(a, size_).read() } == { field!(b, size_).read() })
        && (({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::compare_147 ( LvalueRef::bind((a ).clone()) , LvalueRef ::bind ( (b ).clone() ) , )
        }) == 0);
}
pub type anon_116 = usize;
pub const anon_116___local: anon_116 = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__
{
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: i32,
    #[offset(32)]
    #[byte_size(8)]
    allocator_: std_pmr_polymorphic_allocator_wchar_t_,
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_wchar_t_>>,
    ) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(allocator.read());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>,
    ) {
        let other = other.const_cast();
        {
            temporary!(__tmp_20: Value<std_pmr_polymorphic_allocator_wchar_t_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::constructor_2(this.clone(), LvalueRef::bind(temporary!(__tmp_20 = Rc::new(RefCell::new(  { __cpp2rust_copied_38 ( LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ))) ))
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , )
        };
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(field!(other, allocator_).cloned());
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__release ( LvalueRef::bind((other ).clone()) , )
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i32>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_wchar_t_>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__length ( (chars ).clone() , ) }   , )
        };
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
        return if field!(this, capacity_).read() > (anon_116___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_116___local as usize
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , 0_usize , )
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__,
    > {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<i32> = {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__grow ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            };
        } else {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_72(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>,
    ) -> LvalueRef<
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__,
    > {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(if this == (other) {
            (this).clone()
        } else {
            (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer()
        });
    }
    pub fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >,
    ) -> LvalueRef<
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__,
    > {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            if {
                __cpp2rust_takes_memory_66(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
                };
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__release ( LvalueRef::bind(this.clone()) , )
                };
                {
                    __cpp2rust_move_allocator_79(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            } else {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::data_114 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , )
                };
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::clear ( LvalueRef::bind((other ).clone()) , )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_74(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__,
    > {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this.clone()) , 0_usize , field!(this , size_).read() , chars , n , ) }   ).as_pointer() ) ;
    }
    pub fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__,
    > {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__check ( LvalueRef::bind(this.clone()) , pos , Ptr::<i8 >::from_string_literal(b"basic_string::erase" ) , )
        };
        n = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__limit ( LvalueRef::bind(this.clone()) , pos , n , )
        };
        if n != 0_usize {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__copy ( field!(this , data_).cloned() . offset ( ( pos ) as isize ) , field!(this , data_).cloned() . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( field!(this , size_).read() ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_sub ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<i32>,
        mut chars_n: usize,
    ) -> LvalueRef<
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__,
    > {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__check ( LvalueRef::bind(this.clone()) , pos , Ptr::<i8 >::from_string_literal(b"basic_string::replace" ) , )
        };
        n = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__limit ( LvalueRef::bind(this.clone()) , pos , n , )
        };
        if chars_n == 0_usize {
            return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::erase ( LvalueRef::bind(this.clone()) , pos , n , ) }   ).as_pointer() ) ;
        }
        let mut size: usize = ((field!(this, size_).read()).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if size > field!(this, capacity_).read() {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , size , )
            }
        } else {
            field!(this, capacity_).read()
        };
        let mut replaced: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__copy ( (replaced ).clone() ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::data_114 ( LvalueRef::bind(this.clone()) , ) }   , pos , )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__copy ( replaced . offset ( ( pos ) as isize ) , (chars ).clone() , chars_n , )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__copy ( replaced . offset ( ( pos ) as isize ) . offset ( ( chars_n ) as isize ) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::data_114 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( field!(this , size_).read() ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , size , )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    pub fn data_114(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__data ( LvalueRef::bind(this.clone()) , )
        };
    }
    pub fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>,
    ) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__compare (   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , ) }   , field!(this , size_).read() ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , )
        };
    }
    fn __length(mut chars: Ptr<i32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_21: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_21 = Rc::new(RefCell::new(0_i32)));
                char_traits_eq_113(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_21.as_pointer()),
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
    fn __compare(mut a: Ptr<i32>, mut a_n: usize, mut b: Ptr<i32>, mut b_n: usize) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < a_n) && (i < b_n) {
                'for_body: {
                    if {
                        char_traits_lt_114(
                            LvalueRef::bind(a.offset((i) as isize)),
                            LvalueRef::bind(b.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_114(
                            LvalueRef::bind(b.offset((i) as isize)),
                            LvalueRef::bind(a.offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if a_n < b_n {
            -1_i32
        } else {
            if a_n > b_n { 1 } else { 0 }
        };
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if pos > field!(this, size_).read() {
            std::process::abort();
        }
    }
    fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.const_cast();
        return if n < (field!(this, size_).read()).wrapping_sub(pos) {
            n
        } else {
            (field!(this, size_).read()).wrapping_sub(pos)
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
            let mut allocated: Ptr<i32> = {
                allocator_traits_allocate_117(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    (n).wrapping_add(1_usize),
                )
            };
            {
                let mut i: usize = 0_usize;
                'loop_: while i <= n {
                    'for_body: {
                        {
                            allocator_traits_construct_118(
                                LvalueRef::bind(field_ptr!(this, allocator_)),
                                allocated.offset((i) as isize),
                            )
                        };
                    }
                    i.prefix_inc();
                }
            }
            return allocated;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        {
            if !((allocated).is_null()) {
                {
                    allocator_traits_deallocate_119(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        (allocated).clone(),
                        (n).wrapping_add(1_usize),
                    )
                };
            }
        }
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_52(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            field!(this, data_).write(field!(other, data_).cloned());
            field!(this, size_).write(field!(other, size_).read());
            field!(this, capacity_).write(field!(other, capacity_).read());
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__release ( LvalueRef::bind((other ).clone()) , )
            };
        } else {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::data_114 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::clear ( LvalueRef::bind((other ).clone()) , )
            };
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::max_size ( LvalueRef::bind(this.clone()) , )
        }) {
            std::process::abort();
        }
        return if (   n < ( 2_usize ) . wrapping_mul (   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )   ) && (   n > ( anon_116___local as usize )   ) { ( 2_usize ) . wrapping_mul (   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        };
        let mut grown: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__copy ( (grown ).clone() , field!(this , data_).cloned() , field!(this , size_).read() , )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i32> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
}
impl Destructible
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
    }
}
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__
{
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>,
    ) -> LvalueRef<
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__,
    > {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_92(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
                };
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::__release ( LvalueRef::bind(this.clone()) , )
                };
            }
            ({
                __cpp2rust_copy_allocator_98(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
        }
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::assign_72 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ).as_pointer() ) ;
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >,
    ) -> LvalueRef<
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__,
    > {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::assign_73 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (other ).clone() ) , ) }   ).as_pointer() ) ;
    }
}
thread_local!(
    pub static npos_120: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_eq_5(
    a: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>,
    b: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ field!(a, size_).read() } == { field!(b, size_).read() })
        && (({
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::compare_147(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        }) == 0);
}
pub type anon_121 = usize;
pub const anon_121___local: anon_121 = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ {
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
    allocator_: Simple_wchar_t_,
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ {
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<Simple_wchar_t_>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(allocator.read());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
        >,
    ) {
        let other = other.const_cast();
        {
            temporary!(__tmp_22: Value<Simple_wchar_t_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::constructor_2(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_22 = Rc::new(RefCell::new({
                        __cpp2rust_copied_40(LvalueRef::bind(field_ptr!(other, allocator_)))
                    }))
                )),
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::data_113(
                        LvalueRef::bind((other).clone()),
                    )
                },
                field!(other, size_).read(),
            )
        };
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(field!(other, allocator_).read());
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__release(
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i32>,
        allocator: LvalueRef<Const<Simple_wchar_t_>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__length(
                        (chars).clone(),
                    )
                },
            )
        };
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
        return if field!(this, capacity_).read() > (anon_121___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_121___local as usize
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__set_size(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<i32> = {
                std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__deallocate(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                    old_capacity,
                )
            };
        } else {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__copy(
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
                std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_72(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(if this == (other) {
            (this).clone()
        } else {
            (  { std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::assign_74 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer()
        });
    }
    pub fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            if {
                __cpp2rust_takes_memory_68(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
                };
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__release(
                        LvalueRef::bind(this.clone()),
                    )
                };
                {
                    __cpp2rust_move_allocator_81(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::assign_74(
                        LvalueRef::bind(this.clone()),
                        {
                            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::data_114 ( LvalueRef::bind((other ).clone()) , )
                        },
                        field!(other, size_).read(),
                    )
                };
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::clear(
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_74(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::replace_96(
                    LvalueRef::bind(this.clone()),
                    0_usize,
                    field!(this, size_).read(),
                    chars,
                    n,
                )
            })
            .as_pointer(),
        );
    }
    pub fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::erase"),
            )
        };
        n = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if n != 0_usize {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__copy(
                    field!(this, data_).cloned().offset((pos) as isize),
                    field!(this, data_)
                        .cloned()
                        .offset((pos) as isize)
                        .offset((n) as isize),
                    ((field!(this, size_).read()).wrapping_sub(pos)).wrapping_sub(n),
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_sub(n),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<i32>,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::replace"),
            )
        };
        n = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if chars_n == 0_usize {
            return LvalueRef::bind(
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::erase(
                        LvalueRef::bind(this.clone()),
                        pos,
                        n,
                    )
                })
                .as_pointer(),
            );
        }
        let mut size: usize = ((field!(this, size_).read()).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if size > field!(this, capacity_).read() {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , size , )
            }
        } else {
            field!(this, capacity_).read()
        };
        let mut replaced: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__copy(
                (replaced).clone(),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::data_114(
                        LvalueRef::bind(this.clone()),
                    )
                },
                pos,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__copy(
                replaced.offset((pos) as isize),
                (chars).clone(),
                chars_n,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__copy(
                replaced.offset((pos) as isize).offset((chars_n) as isize),
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::data_114(
                        LvalueRef::bind(this.clone()),
                    )
                })
                .offset((pos) as isize)
                .offset((n) as isize),
                ((field!(this, size_).read()).wrapping_sub(pos)).wrapping_sub(n),
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__set_size(
                LvalueRef::bind(this.clone()),
                size,
            )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    pub fn data_114(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
        >,
    ) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__compare(
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::data_113(
                        LvalueRef::bind(this.clone()),
                    )
                },
                field!(this, size_).read(),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::data_113(
                        LvalueRef::bind((other).clone()),
                    )
                },
                field!(other, size_).read(),
            )
        };
    }
    fn __length(mut chars: Ptr<i32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_23: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_23 = Rc::new(RefCell::new(0_i32)));
                char_traits_eq_113(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_23.as_pointer()),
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
    fn __compare(mut a: Ptr<i32>, mut a_n: usize, mut b: Ptr<i32>, mut b_n: usize) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < a_n) && (i < b_n) {
                'for_body: {
                    if {
                        char_traits_lt_114(
                            LvalueRef::bind(a.offset((i) as isize)),
                            LvalueRef::bind(b.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_114(
                            LvalueRef::bind(b.offset((i) as isize)),
                            LvalueRef::bind(a.offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if a_n < b_n {
            -1_i32
        } else {
            if a_n > b_n { 1 } else { 0 }
        };
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if pos > field!(this, size_).read() {
            std::process::abort();
        }
    }
    fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.const_cast();
        return if n < (field!(this, size_).read()).wrapping_sub(pos) {
            n
        } else {
            (field!(this, size_).read()).wrapping_sub(pos)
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
            let mut allocated: Ptr<i32> = {
                allocator_traits_allocate_122(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    (n).wrapping_add(1_usize),
                )
            };
            {
                let mut i: usize = 0_usize;
                'loop_: while i <= n {
                    'for_body: {
                        {
                            allocator_traits_construct_123(
                                LvalueRef::bind(field_ptr!(this, allocator_)),
                                allocated.offset((i) as isize),
                            )
                        };
                    }
                    i.prefix_inc();
                }
            }
            return allocated;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        {
            if !((allocated).is_null()) {
                {
                    allocator_traits_deallocate_124(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        (allocated).clone(),
                        (n).wrapping_add(1_usize),
                    )
                };
            }
        }
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_55(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            field!(this, data_).write(field!(other, data_).cloned());
            field!(this, size_).write(field!(other, size_).read());
            field!(this, capacity_).write(field!(other, capacity_).read());
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__release(
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::append_56(
                    LvalueRef::bind(this.clone()),
                    {
                        std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::data_114 ( LvalueRef::bind((other ).clone()) , )
                    },
                    field!(other, size_).read(),
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::clear(
                    LvalueRef::bind((other).clone()),
                )
            };
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            std::process::abort();
        }
        return if (n
            < (2_usize).wrapping_mul({
                std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::capacity(
                    LvalueRef::bind(this.clone()),
                )
            }))
            && (n > (anon_121___local as usize))
        {
            (2_usize).wrapping_mul({
                std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::capacity(
                    LvalueRef::bind(this.clone()),
                )
            })
        } else {
            n
        };
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__next_capacity(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        let mut grown: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__copy(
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
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
    }
}
impl CopyAssignable for std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_94(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
                };
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::__release(
                        LvalueRef::bind(this.clone()),
                    )
                };
            }
            ({
                __cpp2rust_copy_allocator_100(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
        }
        return LvalueRef::bind(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::assign_72(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            })
            .as_pointer(),
        );
    }
}
impl MoveAssignable for std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::assign_73(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((other).clone()),
                )
            })
            .as_pointer(),
        );
    }
}
thread_local!(
    pub static npos_125: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_eq_1(
    a: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ field!(a, size_).read() } == { field!(b, size_).read() })
        && (({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::compare_147 ( LvalueRef::bind((a ).clone()) , LvalueRef ::bind ( (b ).clone() ) , )
        }) == 0);
}
pub type anon_126 = usize;
pub const anon_126___local: anon_126 = 7;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<u16>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<u16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u16);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) {
        let other = other.const_cast();
        {
            temporary!(__tmp_24: Value<CxxAllocator<u16> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this.clone(), LvalueRef::bind(temporary!(__tmp_24,   { __cpp2rust_copied_36 ( __tmp_24.as_pointer() , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ) ))
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , )
        };
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_u16);
        field!(this, allocator_).write(Default::default());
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
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , n , )
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<u16>,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() ,   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( (chars ).clone() , ) }   , )
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u16>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_126___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_126___local as usize
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , 0_usize , )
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
    pub fn assign_72(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(if this == (other) {
            (this).clone()
        } else {
            (  { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::assign_74 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer()
        });
    }
    pub fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            if {
                __cpp2rust_takes_memory_64(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
                };
                {
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release ( LvalueRef::bind(this.clone()) , )
                };
                {
                    __cpp2rust_move_allocator_77(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                {
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            } else {
                {
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::assign_74 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_114 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , )
                };
                {
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::clear ( LvalueRef::bind((other ).clone()) , )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_74(
        this: LvalueRef<Self>,
        mut chars: Ptr<u16>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (  { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::replace_96 ( LvalueRef::bind(this.clone()) , 0_usize , field!(this , size_).read() , chars , n , ) }   ).as_pointer() ) ;
    }
    pub fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::erase"),
            )
        };
        n = {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if n != 0_usize {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( field!(this , data_).cloned() . offset ( ( pos ) as isize ) , field!(this , data_).cloned() . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( field!(this , size_).read() ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
            };
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_sub ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<u16>,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::replace"),
            )
        };
        n = {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if chars_n == 0_usize {
            return LvalueRef ::bind ( (  { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::erase ( LvalueRef::bind(this.clone()) , pos , n , ) }   ).as_pointer() ) ;
        }
        let mut size: usize = ((field!(this, size_).read()).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if size > field!(this, capacity_).read() {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(this.clone()) , size , )
            }
        } else {
            field!(this, capacity_).read()
        };
        let mut replaced: Ptr<u16> = {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (replaced).clone(),
                {
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_114 ( LvalueRef::bind(this.clone()) , )
                },
                pos,
            )
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                replaced.offset((pos) as isize),
                (chars).clone(),
                chars_n,
            )
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( replaced . offset ( ( pos ) as isize ) . offset ( ( chars_n ) as isize ) , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_114 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( field!(this , size_).read() ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , size , )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    pub fn data_114(this: LvalueRef<Self>) -> Ptr<u16> {
        let this = this.as_pointer();
        return {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__compare (   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this.clone()) , ) }   , field!(this , size_).read() ,   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , )
        };
    }
    fn __length(mut chars: Ptr<u16>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_25: Value<u16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_25 = Rc::new(RefCell::new(0_u16)));
                char_traits_eq_127(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_25.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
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
    fn __compare(mut a: Ptr<u16>, mut a_n: usize, mut b: Ptr<u16>, mut b_n: usize) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < a_n) && (i < b_n) {
                'for_body: {
                    if {
                        char_traits_lt_128(
                            LvalueRef::bind(a.offset((i) as isize)),
                            LvalueRef::bind(b.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_128(
                            LvalueRef::bind(b.offset((i) as isize)),
                            LvalueRef::bind(a.offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if a_n < b_n {
            -1_i32
        } else {
            if a_n > b_n { 1 } else { 0 }
        };
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<u16> {
        let this = this.as_pointer();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if pos > field!(this, size_).read() {
            std::process::abort();
        }
    }
    fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.const_cast();
        return if n < (field!(this, size_).read()).wrapping_sub(pos) {
            n
        } else {
            (field!(this, size_).read()).wrapping_sub(pos)
        };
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
                (0..(n).wrapping_add(1_usize))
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
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_49(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            field!(this, data_).write(field!(other, data_).cloned());
            field!(this, size_).write(field!(other, size_).read());
            field!(this, capacity_).write(field!(other, capacity_).read());
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release ( LvalueRef::bind((other ).clone()) , )
            };
        } else {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_114 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , )
            };
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::clear ( LvalueRef::bind((other ).clone()) , )
            };
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            std::process::abort();
        }
        return if (   n < ( 2_usize ) . wrapping_mul (   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )   ) && (   n > ( anon_126___local as usize )   ) { ( 2_usize ) . wrapping_mul (   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   ) } else { n } ;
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
}
impl Destructible
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_90(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
                };
                {
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release ( LvalueRef::bind(this.clone()) , )
                };
            }
            ({
                __cpp2rust_copy_allocator_96(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
        }
        return LvalueRef ::bind ( (  { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::assign_72 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ).as_pointer() ) ;
    }
}
impl MoveAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return LvalueRef ::bind ( (  { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::assign_73 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (other ).clone() ) , ) }   ).as_pointer() ) ;
    }
}
thread_local!(
    pub static npos_129: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_eq_2(
    a: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ field!(a, size_).read() } == { field!(b, size_).read() })
        && (({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::compare_147 ( LvalueRef::bind((a ).clone()) , LvalueRef ::bind ( (b ).clone() ) , )
        }) == 0);
}
pub type anon_130 = usize;
pub const anon_130___local: anon_130 = 15;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: i8,
    #[offset(32)]
    #[byte_size(8)]
    allocator_: std_pmr_polymorphic_allocator_char_,
}
impl std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(allocator.read());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    ) {
        let other = other.const_cast();
        {
            temporary!(__tmp_26: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(this.clone(), LvalueRef::bind(temporary!(__tmp_26 = Rc::new(RefCell::new(  { __cpp2rust_copied_37 ( LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ))) ))
        };
        {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , )
        };
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(field!(other, allocator_).cloned());
        {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__release ( LvalueRef::bind((other ).clone()) , )
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i8>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() ,   { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__length ( (chars ).clone() , ) }   , )
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i8>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_130___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_130___local as usize
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__set_size ( LvalueRef::bind(this.clone()) , 0_usize , )
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<i8> = {
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__grow ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
            {
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
            {
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            };
        } else {
            {
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_72(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(if this == (other) {
            (this).clone()
        } else {
            (  { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_74 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer()
        });
    }
    pub fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            if {
                __cpp2rust_takes_memory_65(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
                };
                {
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__release ( LvalueRef::bind(this.clone()) , )
                };
                {
                    __cpp2rust_move_allocator_78(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                {
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            } else {
                {
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_74 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_114 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , )
                };
                {
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::clear ( LvalueRef::bind((other ).clone()) , )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_74(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (  { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::replace_96 ( LvalueRef::bind(this.clone()) , 0_usize , field!(this , size_).read() , chars , n , ) }   ).as_pointer() ) ;
    }
    pub fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = this.as_pointer();
        {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__check ( LvalueRef::bind(this.clone()) , pos , Ptr::<i8 >::from_string_literal(b"basic_string::erase" ) , )
        };
        n = {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__limit ( LvalueRef::bind(this.clone()) , pos , n , )
        };
        if n != 0_usize {
            {
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( field!(this , data_).cloned() . offset ( ( pos ) as isize ) , field!(this , data_).cloned() . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( field!(this , size_).read() ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
            };
            {
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_sub ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<i8>,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = this.as_pointer();
        {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__check ( LvalueRef::bind(this.clone()) , pos , Ptr::<i8 >::from_string_literal(b"basic_string::replace" ) , )
        };
        n = {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__limit ( LvalueRef::bind(this.clone()) , pos , n , )
        };
        if chars_n == 0_usize {
            return LvalueRef ::bind ( (  { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::erase ( LvalueRef::bind(this.clone()) , pos , n , ) }   ).as_pointer() ) ;
        }
        let mut size: usize = ((field!(this, size_).read()).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if size > field!(this, capacity_).read() {
            {
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__next_capacity ( LvalueRef::bind(this.clone()) , size , )
            }
        } else {
            field!(this, capacity_).read()
        };
        let mut replaced: Ptr<i8> = {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        };
        {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( (replaced ).clone() ,   { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_114 ( LvalueRef::bind(this.clone()) , ) }   , pos , )
        };
        {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( replaced . offset ( ( pos ) as isize ) , (chars ).clone() , chars_n , )
        };
        {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( replaced . offset ( ( pos ) as isize ) . offset ( ( chars_n ) as isize ) , ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_114 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( field!(this , size_).read() ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
        };
        {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__set_size ( LvalueRef::bind(this.clone()) , size , )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    pub fn data_114(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__data ( LvalueRef::bind(this.clone()) , )
        };
    }
    pub fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    ) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__compare (   { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind(this.clone()) , ) }   , field!(this , size_).read() ,   { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , )
        };
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_27: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_27 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_131(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_27.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __copy(mut to: Ptr<i8>, mut from: Ptr<i8>, mut n: usize) {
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
    fn __compare(mut a: Ptr<i8>, mut a_n: usize, mut b: Ptr<i8>, mut b_n: usize) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < a_n) && (i < b_n) {
                'for_body: {
                    if {
                        char_traits_lt_132(
                            LvalueRef::bind(a.offset((i) as isize)),
                            LvalueRef::bind(b.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_132(
                            LvalueRef::bind(b.offset((i) as isize)),
                            LvalueRef::bind(a.offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if a_n < b_n {
            -1_i32
        } else {
            if a_n > b_n { 1 } else { 0 }
        };
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if pos > field!(this, size_).read() {
            std::process::abort();
        }
    }
    fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.const_cast();
        return if n < (field!(this, size_).read()).wrapping_sub(pos) {
            n
        } else {
            (field!(this, size_).read()).wrapping_sub(pos)
        };
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_i8);
        }
    }
    fn __release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, data_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        {
            let mut allocated: Ptr<i8> = {
                allocator_traits_allocate_133(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    (n).wrapping_add(1_usize),
                )
            };
            {
                let mut i: usize = 0_usize;
                'loop_: while i <= n {
                    'for_body: {
                        {
                            allocator_traits_construct_134(
                                LvalueRef::bind(field_ptr!(this, allocator_)),
                                allocated.offset((i) as isize),
                            )
                        };
                    }
                    i.prefix_inc();
                }
            }
            return allocated;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i8>, mut n: usize) {
        let this = this.as_pointer();
        {
            if !((allocated).is_null()) {
                {
                    allocator_traits_deallocate_135(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        (allocated).clone(),
                        (n).wrapping_add(1_usize),
                    )
                };
            }
        }
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_50(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            field!(this, data_).write(field!(other, data_).cloned());
            field!(this, size_).write(field!(other, size_).read());
            field!(this, capacity_).write(field!(other, capacity_).read());
            {
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__release ( LvalueRef::bind((other ).clone()) , )
            };
        } else {
            {
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_114 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , )
            };
            {
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::clear ( LvalueRef::bind((other ).clone()) , )
            };
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::max_size ( LvalueRef::bind(this.clone()) , )
        }) {
            std::process::abort();
        }
        return if (   n < ( 2_usize ) . wrapping_mul (   { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::capacity ( LvalueRef::bind(this.clone()) , ) }   )   ) && (   n > ( anon_130___local as usize )   ) { ( 2_usize ) . wrapping_mul (   { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::capacity ( LvalueRef::bind(this.clone()) , ) }   ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        };
        let mut grown: Ptr<i8> = {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        };
        {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( (grown ).clone() , field!(this , data_).cloned() , field!(this , size_).read() , )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i8> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
}
impl Destructible
    for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
    }
}
impl CopyAssignable
    for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__
{
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_91(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
                };
                {
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__release ( LvalueRef::bind(this.clone()) , )
                };
            }
            ({
                __cpp2rust_copy_allocator_97(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
        }
        return LvalueRef ::bind ( (  { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_72 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ).as_pointer() ) ;
    }
}
impl MoveAssignable
    for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return LvalueRef ::bind ( (  { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_73 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (other ).clone() ) , ) }   ).as_pointer() ) ;
    }
}
thread_local!(
    pub static npos_136: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_eq_4(
    a: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    b: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ field!(a, size_).read() } == { field!(b, size_).read() })
        && (({
            std_basic_string_char__std_char_traits_char___Simple_char__::compare_147(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        }) == 0);
}
pub type anon_137 = usize;
pub const anon_137___local: anon_137 = 15;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char__std_char_traits_char___Simple_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: i8,
    #[offset(25)]
    #[byte_size(1)]
    allocator_: Simple_char_,
}
impl std_basic_string_char__std_char_traits_char___Simple_char__ {
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<Simple_char_>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(allocator.read());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    ) {
        let other = other.const_cast();
        {
            temporary!(__tmp_28: Value<Simple_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char__std_char_traits_char___Simple_char__::constructor_2(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_28 = Rc::new(RefCell::new({
                        __cpp2rust_copied_39(LvalueRef::bind(field_ptr!(other, allocator_)))
                    }))
                )),
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Simple_char__::append_56(
                LvalueRef::bind(this.clone()),
                {
                    std_basic_string_char__std_char_traits_char___Simple_char__::data_113(
                        LvalueRef::bind((other).clone()),
                    )
                },
                field!(other, size_).read(),
            )
        };
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__>,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(field!(other, allocator_).read());
        {
            std_basic_string_char__std_char_traits_char___Simple_char__::__release(LvalueRef::bind(
                (other).clone(),
            ))
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i8>,
        allocator: LvalueRef<Const<Simple_char_>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char__std_char_traits_char___Simple_char__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_char__std_char_traits_char___Simple_char__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                {
                    std_basic_string_char__std_char_traits_char___Simple_char__::__length(
                        (chars).clone(),
                    )
                },
            )
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i8>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_137___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_137___local as usize
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char__std_char_traits_char___Simple_char__::__set_size(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__> {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<i8> = {
                std_basic_string_char__std_char_traits_char___Simple_char__::__grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
            {
                std_basic_string_char__std_char_traits_char___Simple_char__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
            {
                std_basic_string_char__std_char_traits_char___Simple_char__::__deallocate(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                    old_capacity,
                )
            };
        } else {
            {
                std_basic_string_char__std_char_traits_char___Simple_char__::__copy(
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
                std_basic_string_char__std_char_traits_char___Simple_char__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_72(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(if this == (other) {
            (this).clone()
        } else {
            ({
                std_basic_string_char__std_char_traits_char___Simple_char__::assign_74(
                    LvalueRef::bind(this.clone()),
                    {
                        std_basic_string_char__std_char_traits_char___Simple_char__::data_113(
                            LvalueRef::bind((other).clone()),
                        )
                    },
                    field!(other, size_).read(),
                )
            })
            .as_pointer()
        });
    }
    pub fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__>,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            if {
                __cpp2rust_takes_memory_67(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_basic_string_char__std_char_traits_char___Simple_char__::__deallocate(
                        LvalueRef::bind(this.clone()),
                        field!(this, data_).cloned(),
                        field!(this, capacity_).read(),
                    )
                };
                {
                    std_basic_string_char__std_char_traits_char___Simple_char__::__release(
                        LvalueRef::bind(this.clone()),
                    )
                };
                {
                    __cpp2rust_move_allocator_80(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                {
                    std_basic_string_char__std_char_traits_char___Simple_char__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_basic_string_char__std_char_traits_char___Simple_char__::assign_74(
                        LvalueRef::bind(this.clone()),
                        {
                            std_basic_string_char__std_char_traits_char___Simple_char__::data_114(
                                LvalueRef::bind((other).clone()),
                            )
                        },
                        field!(other, size_).read(),
                    )
                };
                {
                    std_basic_string_char__std_char_traits_char___Simple_char__::clear(
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_74(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_char__std_char_traits_char___Simple_char__::replace_96(
                    LvalueRef::bind(this.clone()),
                    0_usize,
                    field!(this, size_).read(),
                    chars,
                    n,
                )
            })
            .as_pointer(),
        );
    }
    pub fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__> {
        let this = this.as_pointer();
        {
            std_basic_string_char__std_char_traits_char___Simple_char__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::erase"),
            )
        };
        n = {
            std_basic_string_char__std_char_traits_char___Simple_char__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if n != 0_usize {
            {
                std_basic_string_char__std_char_traits_char___Simple_char__::__copy(
                    field!(this, data_).cloned().offset((pos) as isize),
                    field!(this, data_)
                        .cloned()
                        .offset((pos) as isize)
                        .offset((n) as isize),
                    ((field!(this, size_).read()).wrapping_sub(pos)).wrapping_sub(n),
                )
            };
            {
                std_basic_string_char__std_char_traits_char___Simple_char__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_sub(n),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<i8>,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__> {
        let this = this.as_pointer();
        {
            std_basic_string_char__std_char_traits_char___Simple_char__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::replace"),
            )
        };
        n = {
            std_basic_string_char__std_char_traits_char___Simple_char__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if chars_n == 0_usize {
            return LvalueRef::bind(
                ({
                    std_basic_string_char__std_char_traits_char___Simple_char__::erase(
                        LvalueRef::bind(this.clone()),
                        pos,
                        n,
                    )
                })
                .as_pointer(),
            );
        }
        let mut size: usize = ((field!(this, size_).read()).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if size > field!(this, capacity_).read() {
            {
                std_basic_string_char__std_char_traits_char___Simple_char__::__next_capacity(
                    LvalueRef::bind(this.clone()),
                    size,
                )
            }
        } else {
            field!(this, capacity_).read()
        };
        let mut replaced: Ptr<i8> = {
            std_basic_string_char__std_char_traits_char___Simple_char__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Simple_char__::__copy(
                (replaced).clone(),
                {
                    std_basic_string_char__std_char_traits_char___Simple_char__::data_114(
                        LvalueRef::bind(this.clone()),
                    )
                },
                pos,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Simple_char__::__copy(
                replaced.offset((pos) as isize),
                (chars).clone(),
                chars_n,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Simple_char__::__copy(
                replaced.offset((pos) as isize).offset((chars_n) as isize),
                ({
                    std_basic_string_char__std_char_traits_char___Simple_char__::data_114(
                        LvalueRef::bind(this.clone()),
                    )
                })
                .offset((pos) as isize)
                .offset((n) as isize),
                ((field!(this, size_).read()).wrapping_sub(pos)).wrapping_sub(n),
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Simple_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        {
            std_basic_string_char__std_char_traits_char___Simple_char__::__set_size(
                LvalueRef::bind(this.clone()),
                size,
            )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    pub fn data_114(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return {
            std_basic_string_char__std_char_traits_char___Simple_char__::__data(LvalueRef::bind(
                this.clone(),
            ))
        };
    }
    pub fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    ) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_basic_string_char__std_char_traits_char___Simple_char__::__compare(
                {
                    std_basic_string_char__std_char_traits_char___Simple_char__::data_113(
                        LvalueRef::bind(this.clone()),
                    )
                },
                field!(this, size_).read(),
                {
                    std_basic_string_char__std_char_traits_char___Simple_char__::data_113(
                        LvalueRef::bind((other).clone()),
                    )
                },
                field!(other, size_).read(),
            )
        };
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_29: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_29 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_131(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_29.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __copy(mut to: Ptr<i8>, mut from: Ptr<i8>, mut n: usize) {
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
    fn __compare(mut a: Ptr<i8>, mut a_n: usize, mut b: Ptr<i8>, mut b_n: usize) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < a_n) && (i < b_n) {
                'for_body: {
                    if {
                        char_traits_lt_132(
                            LvalueRef::bind(a.offset((i) as isize)),
                            LvalueRef::bind(b.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_132(
                            LvalueRef::bind(b.offset((i) as isize)),
                            LvalueRef::bind(a.offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if a_n < b_n {
            -1_i32
        } else {
            if a_n > b_n { 1 } else { 0 }
        };
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if pos > field!(this, size_).read() {
            std::process::abort();
        }
    }
    fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.const_cast();
        return if n < (field!(this, size_).read()).wrapping_sub(pos) {
            n
        } else {
            (field!(this, size_).read()).wrapping_sub(pos)
        };
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_i8);
        }
    }
    fn __release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, data_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        {
            let mut allocated: Ptr<i8> = {
                allocator_traits_allocate_138(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    (n).wrapping_add(1_usize),
                )
            };
            {
                let mut i: usize = 0_usize;
                'loop_: while i <= n {
                    'for_body: {
                        {
                            allocator_traits_construct_139(
                                LvalueRef::bind(field_ptr!(this, allocator_)),
                                allocated.offset((i) as isize),
                            )
                        };
                    }
                    i.prefix_inc();
                }
            }
            return allocated;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i8>, mut n: usize) {
        let this = this.as_pointer();
        {
            if !((allocated).is_null()) {
                {
                    allocator_traits_deallocate_140(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        (allocated).clone(),
                        (n).wrapping_add(1_usize),
                    )
                };
            }
        }
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_54(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            field!(this, data_).write(field!(other, data_).cloned());
            field!(this, size_).write(field!(other, size_).read());
            field!(this, capacity_).write(field!(other, capacity_).read());
            {
                std_basic_string_char__std_char_traits_char___Simple_char__::__release(
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                std_basic_string_char__std_char_traits_char___Simple_char__::append_56(
                    LvalueRef::bind(this.clone()),
                    {
                        std_basic_string_char__std_char_traits_char___Simple_char__::data_114(
                            LvalueRef::bind((other).clone()),
                        )
                    },
                    field!(other, size_).read(),
                )
            };
            {
                std_basic_string_char__std_char_traits_char___Simple_char__::clear(LvalueRef::bind(
                    (other).clone(),
                ))
            };
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char__std_char_traits_char___Simple_char__::max_size(LvalueRef::bind(
                this.clone(),
            ))
        }) {
            std::process::abort();
        }
        return if (n
            < (2_usize).wrapping_mul({
                std_basic_string_char__std_char_traits_char___Simple_char__::capacity(
                    LvalueRef::bind(this.clone()),
                )
            }))
            && (n > (anon_137___local as usize))
        {
            (2_usize).wrapping_mul({
                std_basic_string_char__std_char_traits_char___Simple_char__::capacity(
                    LvalueRef::bind(this.clone()),
                )
            })
        } else {
            n
        };
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_char__std_char_traits_char___Simple_char__::__next_capacity(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        let mut grown: Ptr<i8> = {
            std_basic_string_char__std_char_traits_char___Simple_char__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Simple_char__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i8> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
}
impl Destructible for std_basic_string_char__std_char_traits_char___Simple_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char__std_char_traits_char___Simple_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
    }
}
impl CopyAssignable for std_basic_string_char__std_char_traits_char___Simple_char__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_93(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_basic_string_char__std_char_traits_char___Simple_char__::__deallocate(
                        LvalueRef::bind(this.clone()),
                        field!(this, data_).cloned(),
                        field!(this, capacity_).read(),
                    )
                };
                {
                    std_basic_string_char__std_char_traits_char___Simple_char__::__release(
                        LvalueRef::bind(this.clone()),
                    )
                };
            }
            ({
                __cpp2rust_copy_allocator_99(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
        }
        return LvalueRef::bind(
            ({
                std_basic_string_char__std_char_traits_char___Simple_char__::assign_72(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            })
            .as_pointer(),
        );
    }
}
impl MoveAssignable for std_basic_string_char__std_char_traits_char___Simple_char__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__>,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_char__std_char_traits_char___Simple_char__::assign_73(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((other).clone()),
                )
            })
            .as_pointer(),
        );
    }
}
pub type std_memory_order = u32;
pub const std_memory_order_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_memory_order_release: std_memory_order = 3;
pub const std_memory_order_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_memory_order_seq_cst: std_memory_order = 5;
pub fn __cpp2rust_clear_padding_141(_a0: LvalueRef<Ptr<std_pmr_memory_resource>>) {
    let _a0 = _a0.as_pointer();
}
impl std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub  fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<Ptr< std_pmr_memory_resource > >, ) { let value = value.as_pointer(); std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::constructor_2(field_ptr!(this, __base), LvalueRef::bind((value ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_,
}
impl std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub fn load ( this: LvalueRef<Const<Self>> , mut _a0 : std_memory_order , ) -> Ptr< std_pmr_memory_resource > { let this = this.const_cast(); return ::libcc2rs::atomic_load(  { std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::__object ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ) ;
} pub fn exchange ( this: LvalueRef<Const<Self>> , mut value : Ptr< std_pmr_memory_resource > , mut _a1 : std_memory_order , ) -> Ptr< std_pmr_memory_resource > { let this = this.const_cast(); return ::libcc2rs::atomic_exchange(  { std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::__object ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   , value ) ;
} }
impl std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub  fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<Ptr< std_pmr_memory_resource > >, ) { let value = value.as_pointer(); std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::constructor_2_1(field_ptr!(this, __base), LvalueRef::bind((value ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ , }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<std_pmr_memory_resource>,
}
impl std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<Ptr<std_pmr_memory_resource>>) {
        let value = value.as_pointer();
        field!(this, value_).write(value.read());
        {
            {
                __cpp2rust_clear_padding_141(LvalueRef::bind(field_ptr!(this, value_)))
            };
        }
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<Ptr<std_pmr_memory_resource>> {
        let this = this.const_cast();
        return field_ptr!(this, value_);
    }
}
#[derive(
    TypeTraits, CppRecord, TriviallyDefaultConstructible, Destructible, TriviallyDestructible,
)]
#[byte_size(8)]
pub struct std_atomic_std_pmr_memory_resource_ptr_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ , }
impl std_atomic_std_pmr_memory_resource_ptr_ {
    pub fn constructor_2(this: Ptr<Self>, value: Ptr<std_pmr_memory_resource>) {
        let value: Value<Ptr<std_pmr_memory_resource>> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::constructor_2_1(field_ptr!(this, __base), LvalueRef::bind(value .as_pointer() )) ;
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_pmr_memory_resource {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_pmr_memory_resource_VTable>,
}
pub struct std_pmr_memory_resource_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std_pmr_memory_resource>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_pmr_memory_resource>),
    pub __destroy: fn(Ptr<std_pmr_memory_resource>),
    pub do_allocate: fn(LvalueRef<std_pmr_memory_resource>, usize, usize) -> AnyPtr,
    pub do_deallocate: fn(LvalueRef<std_pmr_memory_resource>, AnyPtr, usize, usize),
    pub do_is_equal: fn(
        LvalueRef<Const<std_pmr_memory_resource>>,
        LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool,
}
impl std_pmr_memory_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<std_pmr_memory_resource>(c"NSt3pmr15memory_resourceE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        do_allocate: |__this, __a0, __a1| pure_virtual_call(),
        do_deallocate: |__this, __a0, __a1, __a2| pure_virtual_call(),
        do_is_equal: |__this, __a0| pure_virtual_call(),
    };
    pub fn do_allocate_virtual(
        this: LvalueRef<std_pmr_memory_resource>,
        __a0: usize,
        __a1: usize,
    ) -> AnyPtr {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().do_allocate;
        __f(this, __a0, __a1)
    }
    pub fn do_deallocate_virtual(
        this: LvalueRef<std_pmr_memory_resource>,
        __a0: AnyPtr,
        __a1: usize,
        __a2: usize,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().do_deallocate;
        __f(this, __a0, __a1, __a2)
    }
    pub fn do_is_equal_virtual(
        this: LvalueRef<Const<std_pmr_memory_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_is_equal;
        __f(this, __a0)
    }
}
impl std_pmr_memory_resource {
    fn delete_virtual(__p: Ptr<std_pmr_memory_resource>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_pmr_memory_resource {
    fn destroy_virtual(this: LvalueRef<std_pmr_memory_resource>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_pmr_memory_resource {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_pmr_memory_resource::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_pmr_memory_resource>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_pmr_memory_resource::__VTABLE_0));
    }
    pub fn allocate(this: LvalueRef<Self>, mut bytes: usize, mut alignment: usize) -> AnyPtr {
        let this = this.as_pointer();
        return {
            std_pmr_memory_resource::do_allocate_virtual(
                LvalueRef::bind(this.clone()),
                bytes,
                alignment,
            )
        };
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut memory: AnyPtr,
        mut bytes: usize,
        mut alignment: usize,
    ) {
        let this = this.as_pointer();
        {
            std_pmr_memory_resource::do_deallocate_virtual(
                LvalueRef::bind(this.clone()),
                (memory).clone(),
                bytes,
                alignment,
            )
        };
    }
    pub fn is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_pmr_memory_resource::do_is_equal_virtual(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
}
impl Destructible for std_pmr_memory_resource {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_pmr_memory_resource::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn operator_eq_144(
    a: LvalueRef<Const<std_pmr_memory_resource>>,
    b: LvalueRef<Const<std_pmr_memory_resource>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ (a).clone() } == { (b).clone() })
        || ({
            std_pmr_memory_resource::is_equal(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_pmr___cpp2rust_new_delete_resource {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_pmr_memory_resource,
}
impl std_pmr___cpp2rust_new_delete_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<std_pmr___cpp2rust_new_delete_resource>(
            c"NSt3pmr30__cpp2rust_new_delete_resourceE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_pmr___cpp2rust_new_delete_resource>(
                offset_of_field!(std_pmr___cpp2rust_new_delete_resource, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_pmr___cpp2rust_new_delete_resource>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_pmr___cpp2rust_new_delete_resource>(
                offset_of_field!(std_pmr___cpp2rust_new_delete_resource, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_pmr___cpp2rust_new_delete_resource>(
                offset_of_field!(std_pmr___cpp2rust_new_delete_resource, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        do_allocate: |__this, __a0, __a1| {
            std_pmr___cpp2rust_new_delete_resource::do_allocate(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std_pmr___cpp2rust_new_delete_resource>(
                        offset_of_field!(std_pmr___cpp2rust_new_delete_resource, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        do_deallocate: |__this, __a0, __a1, __a2| {
            std_pmr___cpp2rust_new_delete_resource::do_deallocate(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std_pmr___cpp2rust_new_delete_resource>(
                        offset_of_field!(std_pmr___cpp2rust_new_delete_resource, __base),
                    ),
                ),
                __a0,
                __a1,
                __a2,
            )
        },
        do_is_equal: |__this, __a0| {
            std_pmr___cpp2rust_new_delete_resource::do_is_equal(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std_pmr___cpp2rust_new_delete_resource>(
                        offset_of_field!(std_pmr___cpp2rust_new_delete_resource, __base),
                    ),
                ),
                __a0,
            )
        },
    };
    pub fn do_allocate_virtual(
        this: LvalueRef<std_pmr___cpp2rust_new_delete_resource>,
        __a0: usize,
        __a1: usize,
    ) -> AnyPtr {
        std_pmr_memory_resource::do_allocate_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn do_deallocate_virtual(
        this: LvalueRef<std_pmr___cpp2rust_new_delete_resource>,
        __a0: AnyPtr,
        __a1: usize,
        __a2: usize,
    ) {
        std_pmr_memory_resource::do_deallocate_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
            __a2,
        )
    }
    pub fn do_is_equal_virtual(
        this: LvalueRef<Const<std_pmr___cpp2rust_new_delete_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl std_pmr___cpp2rust_new_delete_resource {
    fn delete_virtual(__p: Ptr<std_pmr___cpp2rust_new_delete_resource>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_pmr___cpp2rust_new_delete_resource {
    fn destroy_virtual(this: LvalueRef<std_pmr___cpp2rust_new_delete_resource>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_pmr___cpp2rust_new_delete_resource {
    fn do_allocate(this: LvalueRef<Self>, mut bytes: usize, mut alignment: usize) -> AnyPtr {
        let this = this.as_pointer();
        if alignment > (16_u64 as usize) {
            return libcc2rs::c_malloc(bytes);
        }
        return libcc2rs::c_malloc(bytes);
    }
    fn do_deallocate(
        this: LvalueRef<Self>,
        mut memory: AnyPtr,
        mut _a1: usize,
        mut alignment: usize,
    ) {
        let this = this.as_pointer();
        if alignment > (16_u64 as usize) {
            libcc2rs::c_free((memory).clone());
        } else {
            libcc2rs::c_free((memory).clone());
        }
    }
    fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (field_ptr!(this, __base)) == (other);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_pmr___cpp2rust_new_delete_resource>>,
    ) {
        let _a0 = _a0.const_cast();
        std_pmr_memory_resource::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_pmr___cpp2rust_new_delete_resource>) {
        let _a0 = _a0.as_pointer();
        std_pmr_memory_resource::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_pmr_memory_resource::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
}
pub fn new_delete_resource_145() -> Ptr<std_pmr_memory_resource> {
    let _ = resource_146.with(|_| ());
    return (*resource_146.with(Value::clone).borrow()).clone();
}
pub fn __cpp2rust_default_resource_147() -> LvalueRef<std_atomic_std_pmr_memory_resource_ptr_> {
    let _ = resource_148.with(|_| ());
    return LvalueRef::bind(resource_148.with(|v| v.as_pointer()));
}
pub fn get_default_resource_149() -> Ptr<std_pmr_memory_resource> {
    return {
        std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::load ( LvalueRef::bind(field_ptr!(field_ptr!((  { __cpp2rust_default_resource_147 ( ) }   ).as_pointer() , __base) , __base) ) , std_memory_order_memory_order_seq_cst , )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_pmr_polymorphic_allocator_char_ {
    #[offset(0)]
    #[byte_size(8)]
    resource_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_polymorphic_allocator_char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn allocate(this: LvalueRef<Self>, mut count: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        if count
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div(::std::mem::size_of::<i8>() as u64) as usize)
        {
            ::libcc2rs::throw(
                {
                    let __p =
                        Ptr::alloc(<std_bad_array_new_length as ZeroInitialization>::zero_init());
                    std_bad_array_new_length::constructor_1(__p.clone());
                    __p
                },
                "bad_array_new_length",
                [
                    ("St20bad_array_new_length", |__p| Box::new(__p)),
                    ("St9bad_alloc", |__p| {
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
        return ({
            std_pmr_memory_resource::allocate(
                LvalueRef::bind(field!(this, resource_).cloned()),
                (count as u64).wrapping_mul(::std::mem::size_of::<i8>() as u64) as usize,
                ::std::mem::align_of::<i8>(),
            )
        })
        .reinterpret_cast::<i8>();
    }
    pub fn deallocate(this: LvalueRef<Self>, mut memory: Ptr<i8>, mut count: usize) {
        let this = this.as_pointer();
        {
            std_pmr_memory_resource::deallocate(
                LvalueRef::bind(field!(this, resource_).cloned()),
                (memory).to_any(),
                (count as u64).wrapping_mul(::std::mem::size_of::<i8>() as u64) as usize,
                ::std::mem::align_of::<i8>(),
            )
        };
    }
    pub fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
    ) -> std_pmr_polymorphic_allocator_char_ {
        let this = this.const_cast();
        return <std_pmr_polymorphic_allocator_char_>::default();
    }
    pub fn resource(this: LvalueRef<Const<Self>>) -> Ptr<std_pmr_memory_resource> {
        let this = this.const_cast();
        return field!(this, resource_).cloned();
    }
    pub fn construct_8_char(this: LvalueRef<Self>, mut object: Ptr<i8>) {
        let this = this.as_pointer();
        {
            let __p = ((object).to_any()).reinterpret_cast::<i8>();
            (__p.clone()).write(  { std___cpp2rust_using_allocator_char_::make_1_class_std_pmr_polymorphic_allocator_char_ ( LvalueRef ::bind ( (this ).clone() ) , ) }   ) ;
            __p
        };
    }
}
impl Default for std_pmr_polymorphic_allocator_char_ {
    fn default() -> Self {
        {
            std_pmr_polymorphic_allocator_char_ {
                resource_: ({ get_default_resource_149() }),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_pmr_polymorphic_allocator_wchar_t_ {
    #[offset(0)]
    #[byte_size(8)]
    resource_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_polymorphic_allocator_wchar_t_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn allocate(this: LvalueRef<Self>, mut count: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        if count
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize)
        {
            ::libcc2rs::throw(
                {
                    let __p =
                        Ptr::alloc(<std_bad_array_new_length as ZeroInitialization>::zero_init());
                    std_bad_array_new_length::constructor_1(__p.clone());
                    __p
                },
                "bad_array_new_length",
                [
                    ("St20bad_array_new_length", |__p| Box::new(__p)),
                    ("St9bad_alloc", |__p| {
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
        return ({
            std_pmr_memory_resource::allocate(
                LvalueRef::bind(field!(this, resource_).cloned()),
                (count as u64).wrapping_mul(::std::mem::size_of::<i32>() as u64) as usize,
                ::std::mem::align_of::<i32>(),
            )
        })
        .reinterpret_cast::<i32>();
    }
    pub fn deallocate(this: LvalueRef<Self>, mut memory: Ptr<i32>, mut count: usize) {
        let this = this.as_pointer();
        {
            std_pmr_memory_resource::deallocate(
                LvalueRef::bind(field!(this, resource_).cloned()),
                (memory).to_any(),
                (count as u64).wrapping_mul(::std::mem::size_of::<i32>() as u64) as usize,
                ::std::mem::align_of::<i32>(),
            )
        };
    }
    pub fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
    ) -> std_pmr_polymorphic_allocator_wchar_t_ {
        let this = this.const_cast();
        return <std_pmr_polymorphic_allocator_wchar_t_>::default();
    }
    pub fn resource(this: LvalueRef<Const<Self>>) -> Ptr<std_pmr_memory_resource> {
        let this = this.const_cast();
        return field!(this, resource_).cloned();
    }
    pub fn construct_8_wchar_t(this: LvalueRef<Self>, mut object: Ptr<i32>) {
        let this = this.as_pointer();
        {
            let __p = ((object).to_any()).reinterpret_cast::<i32>();
            (__p.clone()).write(  { std___cpp2rust_using_allocator_wchar_t_::make_1_class_std_pmr_polymorphic_allocator_wchar_t_ ( LvalueRef ::bind ( (this ).clone() ) , ) }   ) ;
            __p
        };
    }
}
impl Default for std_pmr_polymorphic_allocator_wchar_t_ {
    fn default() -> Self {
        {
            std_pmr_polymorphic_allocator_wchar_t_ {
                resource_: ({ get_default_resource_149() }),
            }
        }
    }
}
pub fn operator_eq_51(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_eq_144(
            LvalueRef::bind({
                std_pmr_polymorphic_allocator_char_::resource(LvalueRef::bind((a).clone()))
            }),
            LvalueRef::bind({
                std_pmr_polymorphic_allocator_char_::resource(LvalueRef::bind((b).clone()))
            }),
        )
    };
}
pub fn operator_eq_53(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_wchar_t_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_wchar_t_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_eq_144(
            LvalueRef::bind({
                std_pmr_polymorphic_allocator_wchar_t_::resource(LvalueRef::bind((a).clone()))
            }),
            LvalueRef::bind({
                std_pmr_polymorphic_allocator_wchar_t_::resource(LvalueRef::bind((b).clone()))
            }),
        )
    };
}
thread_local!(
    static resource_146: Value<Ptr<std_pmr_memory_resource>> = Rc::new(RefCell::new(
        ({
            let __p = Ptr::alloc(
                <std_pmr___cpp2rust_new_delete_resource as ZeroInitialization>::zero_init(),
            );
            std_pmr___cpp2rust_new_delete_resource::constructor_1(__p.clone());
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base)),
    ));
);
thread_local!(
    static resource_148: Value<std_atomic_std_pmr_memory_resource_ptr_> = {
        let __v: Value<std_atomic_std_pmr_memory_resource_ptr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_atomic_std_pmr_memory_resource_ptr_::constructor_2(__v.as_pointer(), {
            new_delete_resource_145()
        });
        __v
    };
);
thread_local!(
    pub static __is_ratio_v_150: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_151: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_152: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_std_basic_string_char__ {}
impl std___cpp2rust_key_of_set_std_basic_string_char__ {
    pub fn key(value: LvalueRef<Const<Vec<i8>>>) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___
{}
impl std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { pub fn key ( value: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >> { let value = value.const_cast(); return LvalueRef ::bind ( (value ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___
{}
impl std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ { pub fn key ( value: LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>, ) -> LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >> { let value = value.const_cast(); return LvalueRef ::bind ( (value ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{}
impl std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub fn key ( value: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) -> LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >> { let value = value.const_cast(); return LvalueRef ::bind ( (value ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___
{}
impl std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ { pub fn key ( value: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>, ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >> { let value = value.const_cast(); return LvalueRef ::bind ( (value ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char___ {
}
impl std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char___ {
    pub fn key(
        value: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    ) -> LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___
{}
impl
    std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___
{
    pub fn key(
        value: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
        >,
    ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>
    {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_basic_string_char__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<Vec<i8>>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_basic_string_char__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<Vec<i8>>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<Vec<i8>> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_28 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_basic_string_char__>::null() , __allocator_ : Ptr::<CxxAllocator<Vec<i8>>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_29 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____ { __node_ : Ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___>::null() , __allocator_ : Ptr::<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_30 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____ { __node_ : Ptr::<std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___>::null() , __allocator_ : Ptr::<CxxAllocator<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_31 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { __node_ : Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>::null() , __allocator_ : Ptr::<CxxAllocator<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_32 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____ { __node_ : Ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___>::null() , __allocator_ : Ptr::<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_:
        Ptr<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_:
        Ptr<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_33 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____ { __node_ : Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___>::null() , __allocator_ : Ptr::<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_34 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____ { __node_ : Ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___>::null() , __allocator_ : Ptr::<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_basic_string_char___true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { position : <std___cpp2rust_hash_iterator_std_basic_string_char___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____ { position : <std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____ { position : <std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { position : <std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____ { position : <std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____ { position : <std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char_____std_basic_string_char__std_char_traits_char___Simple_char____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____ { position : <std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____ >::default() , } } } }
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
impl std___cpp2rust_hash_node_std_basic_string_char__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<Vec<i8>>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
impl std___cpp2rust_hash_node_std_basic_string_char__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
impl std___cpp2rust_hash_node_std_basic_string_char__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_hash_node_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl std___cpp2rust_hash_node_std_basic_string_char__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        field!(this, code).write({ (*_a0.upgrade().deref()).code });
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { pub  fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(field_ptr!(this, value), LvalueRef::bind((args ).clone() )) ;
} }
impl std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(field_ptr!(this, value), LvalueRef::bind((args ).clone() )) ;
} }
impl std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(field_ptr!(this, value), RvalueRef::bind((args ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(32)]
    pub value: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
}
impl std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(field!(_a0, __base).cloned() ); field!(this, code).write(field!(_a0, code).read() ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(field_ptr!(this, value), LvalueRef::bind(field_ptr!(_a0 , value) )) ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base .clone() } ); field!(this, code).write({ (*_a0.upgrade().deref()) . code  } ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(field_ptr!(this, value), RvalueRef::bind(field_ptr!(_a0 , value) )) ;
} }
impl std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ { pub  fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_3(field_ptr!(this, value), LvalueRef::bind((args ).clone() )) ;
} }
impl std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_3(field_ptr!(this, value), LvalueRef::bind((args ).clone() )) ;
} }
impl std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_4(field_ptr!(this, value), RvalueRef::bind((args ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(32)]
    pub value: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
}
impl std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(field!(_a0, __base).cloned() ); field!(this, code).write(field!(_a0, code).read() ); std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_3(field_ptr!(this, value), LvalueRef::bind(field_ptr!(_a0 , value) )) ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base .clone() } ); field!(this, code).write({ (*_a0.upgrade().deref()) . code  } ); std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_4(field_ptr!(this, value), RvalueRef::bind(field_ptr!(_a0 , value) )) ;
} }
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(field_ptr!(this, value), LvalueRef::bind((args ).clone() )) ;
} }
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(field_ptr!(this, value), LvalueRef::bind((args ).clone() )) ;
} }
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_4(field_ptr!(this, value), RvalueRef::bind((args ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(40)]
    pub value: std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
}
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(field!(_a0, __base).cloned() ); field!(this, code).write(field!(_a0, code).read() ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(field_ptr!(this, value), LvalueRef::bind(field_ptr!(_a0 , value) )) ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base .clone() } ); field!(this, code).write({ (*_a0.upgrade().deref()) . code  } ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_4(field_ptr!(this, value), RvalueRef::bind(field_ptr!(_a0 , value) )) ;
} }
impl std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ { pub  fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::constructor_3(field_ptr!(this, value), LvalueRef::bind((args ).clone() )) ;
} }
impl std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::constructor_3(field_ptr!(this, value), LvalueRef::bind((args ).clone() )) ;
} }
impl std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::constructor_4(field_ptr!(this, value), RvalueRef::bind((args ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(40)]
    pub value:
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__,
}
impl std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(field!(_a0, __base).cloned() ); field!(this, code).write(field!(_a0, code).read() ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::constructor_3(field_ptr!(this, value), LvalueRef::bind(field_ptr!(_a0 , value) )) ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base .clone() } ); field!(this, code).write({ (*_a0.upgrade().deref()) . code  } ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::constructor_4(field_ptr!(this, value), RvalueRef::bind(field_ptr!(_a0 , value) )) ;
} }
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        std_basic_string_char__std_char_traits_char___Simple_char__::constructor_3(
            field_ptr!(this, value),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        std_basic_string_char__std_char_traits_char___Simple_char__::constructor_3(
            field_ptr!(this, value),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ {
    pub fn constructor_1_3(
        this: Ptr<Self>,
        args: RvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        std_basic_string_char__std_char_traits_char___Simple_char__::constructor_4(
            field_ptr!(this, value),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(32)]
    pub value: std_basic_string_char__std_char_traits_char___Simple_char__,
}
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ >>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(field!(_a0, __base).cloned());
        field!(this, code).write(field!(_a0, code).read());
        std_basic_string_char__std_char_traits_char___Simple_char__::constructor_3(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        field!(this, code).write({ (*_a0.upgrade().deref()).code });
        std_basic_string_char__std_char_traits_char___Simple_char__::constructor_4(
            field_ptr!(this, value),
            RvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
}
impl
    std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___
{
    pub fn constructor_1_1(
        this: Ptr<Self>,
        args: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
        >,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::constructor_3(
            field_ptr!(this, value),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl
    std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___
{
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::constructor_3(
            field_ptr!(this, value),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl
    std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___
{
    pub fn constructor_1_3(
        this: Ptr<Self>,
        args: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::constructor_4(
            field_ptr!(this, value),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(32)]
    pub value: std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__,
}
impl
    std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___
{
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ >>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(field!(_a0, __base).cloned());
        field!(this, code).write(field!(_a0, code).read());
        std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::constructor_3(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        field!(this, code).write({ (*_a0.upgrade().deref()).code });
        std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::constructor_4(
            field_ptr!(this, value),
            RvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
}
pub fn __cpp2rust_next_bucket_count_154(mut n: usize) -> usize {
    if n < 14_usize {
        return ({
            let __idx0 = (n) as usize;
            small_155.with(|rc| rc.borrow()[__idx0])
        }) as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while count > 0_usize {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_156.with(|rc| rc.borrow()[__idx0])
        }) as usize)
            < n
        {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return if first
        < (::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div(::std::mem::size_of::<u32>() as usize)
    {
        ({
            let __idx0 = (first) as usize;
            primes_156.with(|rc| rc.borrow()[__idx0])
        }) as usize
    } else {
        n | 1_usize
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_basic_string_char___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_basic_string_char___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field_ref!(
                (field!(this, __link_).cloned()).map_non_null(|__p| {
                    __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__>(
                        offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__, __base),
                    )
                }),
                value
            )
            .as_pointer(),
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_basic_string_char___true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_basic_string_char___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_basic_string_char___true_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Const<Vec<i8>>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_basic_string_char___true_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_basic_string_char___true_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ > { let this = this.as_pointer(); field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ = (  * this .upgrade().deref()   ).clone() ;
;
;
field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { type DifferenceType = isize ; type ValueType = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ; type Pointer = Ptr< std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > ; type Reference = LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ > { let this = this.as_pointer(); field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ = (  * this .upgrade().deref()   ).clone() ;
;
;
field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { type DifferenceType = isize ; type ValueType = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ; type Pointer = Ptr< std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > ; type Reference = LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ > { let this = this.as_pointer(); field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ = (  * this .upgrade().deref()   ).clone() ;
;
;
field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { type DifferenceType = isize ; type ValueType = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ; type Pointer = Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > ; type Reference = LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ > { let this = this.as_pointer(); field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ = (  * this .upgrade().deref()   ).clone() ;
;
;
field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { type DifferenceType = isize ; type ValueType = std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ ; type Pointer = Ptr< std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ > ; type Reference = LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl
    std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_
{
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__>> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___, __base))) , value) ) ;
    }    pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ >{
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }    pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_{
        let this = this.as_pointer();
        let mut old : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ = (  * this .upgrade().deref()   ).clone() ;
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ { type DifferenceType = isize ; type ValueType = std_basic_string_char__std_char_traits_char___Simple_char__ ; type Pointer = Ptr< std_basic_string_char__std_char_traits_char___Simple_char__ > ; type Reference = LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__ >>; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ > { let this = this.as_pointer(); field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ = (  * this .upgrade().deref()   ).clone() ;
;
;
field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { type DifferenceType = isize ; type ValueType = std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ ; type Pointer = Ptr< std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ > ; type Reference = LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ >>; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
pub fn operator_ne_157(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_char___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_158(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_159(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_160(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_161(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_162(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_163(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_basic_string_char___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_basic_string_char___true_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_basic_string_char___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Const<Vec<i8>>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ , #[offset(8)] pub __bucket_ : usize , #[offset(16)] pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { type DifferenceType = isize ; type ValueType = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ; type Pointer = Ptr< std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > ; type Reference = LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ , #[offset(8)] pub __bucket_ : usize , #[offset(16)] pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { type DifferenceType = isize ; type ValueType = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ; type Pointer = Ptr< std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > ; type Reference = LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ , #[offset(8)] pub __bucket_ : usize , #[offset(16)] pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { type DifferenceType = isize ; type ValueType = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ; type Pointer = Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > ; type Reference = LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ , #[offset(8)] pub __bucket_ : usize , #[offset(16)] pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { type DifferenceType = isize ; type ValueType = std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ ; type Pointer = Ptr< std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ > ; type Reference = LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ , #[offset(8)] pub __bucket_ : usize , #[offset(16)] pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ { type DifferenceType = isize ; type ValueType = std_basic_string_char__std_char_traits_char___Simple_char__ ; type Pointer = Ptr< std_basic_string_char__std_char_traits_char___Simple_char__ > ; type Reference = LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__ >>; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ , #[offset(8)] pub __bucket_ : usize , #[offset(16)] pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { type DifferenceType = isize ; type ValueType = std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ ; type Pointer = Ptr< std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ > ; type Reference = LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ >>; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_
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
    hash_: std_hash_std_basic_string_char__,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_basic_string_char__,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<Vec<i8>> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_char__ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__ >>, allocator: LvalueRef<Const<CxxAllocator<Vec<i8>> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__insert_all_80_const_class_std_basic_string_char__ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , buckets , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_41 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_41 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_char___true_>, Value<bool>) > , value: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize = StringHash::hash( &(*(  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast().upgrade().deref())  ) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__ > =   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__find_91_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_77_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__count_90_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_56 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_30: Value<std___cpp2rust_hash_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_30 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_157 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_30.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_char___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_77_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_basic_string_char___true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_basic_string_char___true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( field_ref!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__, __base))) , value).as_pointer() ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_154 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if   ( field!(this , size_).read() ) . wrapping_add ( n ) <= field!(this , next_resize_).read()   { ;
return ;
;
} let mut size : usize = ( field!(this , size_).read() ) . wrapping_add ( n ) ;
;
;
if (   field!(this , next_resize_).read() == 0_usize   ) && (   size < 11_usize   ) { size = 11_usize ;
} let mut needed : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
if   needed >= ( field!(this , bucket_count_).read() as f64 )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   count < ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize )   { count = ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( (link ).clone() ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_char___true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__ > , ) { let this = this.as_pointer(); let mut code : usize = StringHash::hash( &(*(  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( field_ref!(node , value).as_pointer() ) , ) }   ).const_cast().upgrade().deref())  ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_basic_string_char__ > =   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__find_91_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( field_ref!(node , value).as_pointer() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__ > =   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_77_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ref!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__, __base))) , value).as_pointer() ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_77_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __insert_all_80_const_class_std_basic_string_char__ptr ( this: LvalueRef<Self> , mut first : Ptr< Vec<i8> > , mut last : Ptr< Vec<i8> > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) } ) ;
'loop_: while  { (first ).clone() } != { (last ).clone() }  { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_char___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::insert_41 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} ;
first . prefix_inc () ;
} } fn __count_90_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut link : Ptr< std___cpp2rust_hash_link > = (  { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__find_91_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , { StringHash::hash( &(*key.upgrade().deref())  )  } , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   { std_equal_to_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { count . prefix_inc () ;
link = field!(link , next).cloned() ;
} return count ;
} fn __find_91_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_basic_string_char__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_basic_string_char__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_101 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_69 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_82 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_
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
    hash_: std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___,
    #[offset(49)]
    #[byte_size(1)]
    equal_:
        std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___,
    #[offset(50)]
    #[byte_size(1)]
    allocator_:
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
}
impl std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >>, allocator: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__insert_all_80_const_class_std_basic_string_wchar_t__ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , buckets , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_42 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_41 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_>, Value<bool>) > , value: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize =   { std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > =   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__find_91_class_std_basic_string_wchar_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__new_77_const_class_std_basic_string_wchar_t__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__count_90_class_std_basic_string_wchar_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > , ) { let this = this.const_cast();   { __cpp2rust_delete_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_57 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_31: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_31 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_158 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_31.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__new_77_class_std_basic_string_wchar_t_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_154 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if   ( field!(this , size_).read() ) . wrapping_add ( n ) <= field!(this , next_resize_).read()   { ;
return ;
;
} let mut size : usize = ( field!(this , size_).read() ) . wrapping_add ( n ) ;
;
;
if (   field!(this , next_resize_).read() == 0_usize   ) && (   size < 11_usize   ) { size = 11_usize ;
} let mut needed : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
if   needed >= ( field!(this , bucket_count_).read() as f64 )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   count < ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize )   { count = ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( (link ).clone() ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > =   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__find_91_class_std_basic_string_wchar_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > =   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__new_77_class_std_basic_string_wchar_t__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_77_const_class_std_basic_string_wchar_t__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_basic_string_wchar_t__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_basic_string_wchar_t_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __insert_all_80_const_class_std_basic_string_wchar_t__ptr ( this: LvalueRef<Self> , mut first : Ptr< std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > , mut last : Ptr< std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) } ) ;
'loop_: while  { (first ).clone() } != { (last ).clone() }  { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::insert_41 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} ;
first . prefix_inc () ;
} } fn __count_90_class_std_basic_string_wchar_t_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut link : Ptr< std___cpp2rust_hash_link > = (  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__find_91_class_std_basic_string_wchar_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   { std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { count . prefix_inc () ;
link = field!(link , next).cloned() ;
} return count ;
} fn __find_91_class_std_basic_string_wchar_t_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_102 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_70 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_83 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_ { #[offset(0)] #[byte_size(8)] head_ : Ptr< std___cpp2rust_hash_link > , #[offset(8)] #[byte_size(8)] buckets_ : Ptr< Ptr< std___cpp2rust_hash_link > > , #[offset(16)] bucket_count_ : usize , #[offset(24)] size_ : usize , #[offset(32)] max_load_factor_ : f32 , #[offset(40)] next_resize_ : usize , #[offset(48)] #[byte_size(1)] hash_ : std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ , #[offset(49)] #[byte_size(1)] equal_ : std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ , #[offset(50)] #[byte_size(1)] allocator_ : CxxAllocator<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__> , }
impl std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >>, allocator: LvalueRef<Const<CxxAllocator<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__insert_all_80_const_class_std_basic_string_char16_t__ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , buckets , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_43 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_41 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_>, Value<bool>) > , value: LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize =   { std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > =   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__find_91_class_std_basic_string_char16_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__new_77_const_class_std_basic_string_char16_t__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__count_90_class_std_basic_string_char16_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > , ) { let this = this.const_cast();   { __cpp2rust_delete_30 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_58 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_32: Value<std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_32 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_159 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_32.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__new_77_class_std_basic_string_char16_t_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_154 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if   ( field!(this , size_).read() ) . wrapping_add ( n ) <= field!(this , next_resize_).read()   { ;
return ;
;
} let mut size : usize = ( field!(this , size_).read() ) . wrapping_add ( n ) ;
;
;
if (   field!(this , next_resize_).read() == 0_usize   ) && (   size < 11_usize   ) { size = 11_usize ;
} let mut needed : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
if   needed >= ( field!(this , bucket_count_).read() as f64 )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   count < ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize )   { count = ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( (link ).clone() ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > =   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__find_91_class_std_basic_string_char16_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > =   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__new_77_class_std_basic_string_char16_t__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_77_const_class_std_basic_string_char16_t__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_basic_string_char16_t__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_basic_string_char16_t_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __insert_all_80_const_class_std_basic_string_char16_t__ptr ( this: LvalueRef<Self> , mut first : Ptr< std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > , mut last : Ptr< std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) } ) ;
'loop_: while  { (first ).clone() } != { (last ).clone() }  { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::insert_41 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} ;
first . prefix_inc () ;
} } fn __count_90_class_std_basic_string_char16_t_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut link : Ptr< std___cpp2rust_hash_link > = (  { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__find_91_class_std_basic_string_char16_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   { std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { count . prefix_inc () ;
link = field!(link , next).cloned() ;
} return count ;
} fn __find_91_class_std_basic_string_char16_t_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_103 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_71 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_84 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ { #[offset(0)] #[byte_size(8)] head_ : Ptr< std___cpp2rust_hash_link > , #[offset(8)] #[byte_size(8)] buckets_ : Ptr< Ptr< std___cpp2rust_hash_link > > , #[offset(16)] bucket_count_ : usize , #[offset(24)] size_ : usize , #[offset(32)] max_load_factor_ : f32 , #[offset(40)] next_resize_ : usize , #[offset(48)] #[byte_size(1)] hash_ : std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , #[offset(49)] #[byte_size(1)] equal_ : std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , #[offset(50)] #[byte_size(1)] allocator_ : CxxAllocator<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> , }
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, allocator: LvalueRef<Const<CxxAllocator<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__insert_all_80_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , buckets , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_44 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_41 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_>, Value<bool>) > , value: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize =   { std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > =   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__find_91_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__new_77_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__count_90_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , ) { let this = this.const_cast();   { __cpp2rust_delete_31 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_59 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_33: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_33 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_160 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_33.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__new_77_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_154 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if   ( field!(this , size_).read() ) . wrapping_add ( n ) <= field!(this , next_resize_).read()   { ;
return ;
;
} let mut size : usize = ( field!(this , size_).read() ) . wrapping_add ( n ) ;
;
;
if (   field!(this , next_resize_).read() == 0_usize   ) && (   size < 11_usize   ) { size = 11_usize ;
} let mut needed : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
if   needed >= ( field!(this , bucket_count_).read() as f64 )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   count < ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize )   { count = ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( (link ).clone() ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > =   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__find_91_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > =   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__new_77_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_77_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __insert_all_80_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ptr ( this: LvalueRef<Self> , mut first : Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , mut last : Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) } ) ;
'loop_: while  { (first ).clone() } != { (last ).clone() }  { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::insert_41 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} ;
first . prefix_inc () ;
} } fn __count_90_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut link : Ptr< std___cpp2rust_hash_link > = (  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__find_91_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   { std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { count . prefix_inc () ;
link = field!(link , next).cloned() ;
} return count ;
} fn __find_91_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_104 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_72 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_85 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_ { #[offset(0)] #[byte_size(8)] head_ : Ptr< std___cpp2rust_hash_link > , #[offset(8)] #[byte_size(8)] buckets_ : Ptr< Ptr< std___cpp2rust_hash_link > > , #[offset(16)] bucket_count_ : usize , #[offset(24)] size_ : usize , #[offset(32)] max_load_factor_ : f32 , #[offset(40)] next_resize_ : usize , #[offset(48)] #[byte_size(1)] hash_ : std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ , #[offset(49)] #[byte_size(1)] equal_ : std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ , #[offset(50)] #[byte_size(1)] allocator_ : CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> , }
impl std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ >>, allocator: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__insert_all_80_const_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___class_std_pmr_polymorphic_allocator_wchar_t____ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , buckets , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_45 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_41 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_>, Value<bool>) > , value: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize =   { std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > =   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__find_91_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___class_std_pmr_polymorphic_allocator_wchar_t___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__new_77_const_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___class_std_pmr_polymorphic_allocator_wchar_t____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__count_90_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___class_std_pmr_polymorphic_allocator_wchar_t___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > , ) { let this = this.const_cast();   { __cpp2rust_delete_32 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_60 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_34: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_34 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_161 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_34.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__new_77_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___class_std_pmr_polymorphic_allocator_wchar_t___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_154 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if   ( field!(this , size_).read() ) . wrapping_add ( n ) <= field!(this , next_resize_).read()   { ;
return ;
;
} let mut size : usize = ( field!(this , size_).read() ) . wrapping_add ( n ) ;
;
;
if (   field!(this , next_resize_).read() == 0_usize   ) && (   size < 11_usize   ) { size = 11_usize ;
} let mut needed : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
if   needed >= ( field!(this , bucket_count_).read() as f64 )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   count < ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize )   { count = ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( (link ).clone() ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > =   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__find_91_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___class_std_pmr_polymorphic_allocator_wchar_t___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > =   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__new_77_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___class_std_pmr_polymorphic_allocator_wchar_t____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_77_const_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___class_std_pmr_polymorphic_allocator_wchar_t____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___class_std_pmr_polymorphic_allocator_wchar_t____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___class_std_pmr_polymorphic_allocator_wchar_t___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __insert_all_80_const_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___class_std_pmr_polymorphic_allocator_wchar_t____ptr ( this: LvalueRef<Self> , mut first : Ptr< std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ > , mut last : Ptr< std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) } ) ;
'loop_: while  { (first ).clone() } != { (last ).clone() }  { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::insert_41 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} ;
first . prefix_inc () ;
} } fn __count_90_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___class_std_pmr_polymorphic_allocator_wchar_t___ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut link : Ptr< std___cpp2rust_hash_link > = (  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__find_91_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___class_std_pmr_polymorphic_allocator_wchar_t___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   { std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { count . prefix_inc () ;
link = field!(link , next).cloned() ;
} return count ;
} fn __find_91_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___class_std_pmr_polymorphic_allocator_wchar_t___ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_105 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_73 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_86 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_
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
    hash_: std_hash_std_basic_string_char__std_char_traits_char___Simple_char___,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char___,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__>,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<std_basic_string_char__std_char_traits_char___Simple_char__> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_char__std_char_traits_char___Simple_char___ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char___ >>, allocator: LvalueRef<Const<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__insert_all_80_const_class_std_basic_string_char__struct_std_char_traits_char___struct_Simple_char____ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , buckets , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_46 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_41 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_>, Value<bool>) > , value: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__ >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize =   { std_hash_std_basic_string_char__std_char_traits_char___Simple_char___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ > =   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__find_91_class_std_basic_string_char__struct_std_char_traits_char___struct_Simple_char___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__new_77_const_class_std_basic_string_char__struct_std_char_traits_char___struct_Simple_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__count_90_class_std_basic_string_char__struct_std_char_traits_char___struct_Simple_char___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ > , ) { let this = this.const_cast();   { __cpp2rust_delete_33 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_61 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_35: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_35 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_162 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_35.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__new_77_class_std_basic_string_char__struct_std_char_traits_char___struct_Simple_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__ >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_154 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if   ( field!(this , size_).read() ) . wrapping_add ( n ) <= field!(this , next_resize_).read()   { ;
return ;
;
} let mut size : usize = ( field!(this , size_).read() ) . wrapping_add ( n ) ;
;
;
if (   field!(this , next_resize_).read() == 0_usize   ) && (   size < 11_usize   ) { size = 11_usize ;
} let mut needed : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
if   needed >= ( field!(this , bucket_count_).read() as f64 )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   count < ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize )   { count = ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( (link ).clone() ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_std_basic_string_char__std_char_traits_char___Simple_char___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ > =   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__find_91_class_std_basic_string_char__struct_std_char_traits_char___struct_Simple_char___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ > =   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__new_77_class_std_basic_string_char__struct_std_char_traits_char___struct_Simple_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_77_const_class_std_basic_string_char__struct_std_char_traits_char___struct_Simple_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__ >>, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_basic_string_char__struct_std_char_traits_char___struct_Simple_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_basic_string_char__struct_std_char_traits_char___struct_Simple_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_basic_string_char__std_char_traits_char___Simple_char__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __insert_all_80_const_class_std_basic_string_char__struct_std_char_traits_char___struct_Simple_char____ptr ( this: LvalueRef<Self> , mut first : Ptr< std_basic_string_char__std_char_traits_char___Simple_char__ > , mut last : Ptr< std_basic_string_char__std_char_traits_char___Simple_char__ > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) } ) ;
'loop_: while  { (first ).clone() } != { (last ).clone() }  { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::insert_41 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} ;
first . prefix_inc () ;
} } fn __count_90_class_std_basic_string_char__struct_std_char_traits_char___struct_Simple_char___ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut link : Ptr< std___cpp2rust_hash_link > = (  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__find_91_class_std_basic_string_char__struct_std_char_traits_char___struct_Simple_char___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { std_hash_std_basic_string_char__std_char_traits_char___Simple_char___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   { std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { count . prefix_inc () ;
link = field!(link , next).cloned() ;
} return count ;
} fn __find_91_class_std_basic_string_char__struct_std_char_traits_char___struct_Simple_char___ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__ >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___Simple_char___>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_106 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_74 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_87 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_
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
    hash_: std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
}
impl std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ >>, allocator: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__insert_all_80_const_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___struct_Simple_wchar_t____ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , buckets , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_47 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_41 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_>, Value<bool>) > , value: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize =   { std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > =   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__find_91_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___struct_Simple_wchar_t___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__new_77_const_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___struct_Simple_wchar_t____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__count_90_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___struct_Simple_wchar_t___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > , ) { let this = this.const_cast();   { __cpp2rust_delete_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_62 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_36: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_36 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_163 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_36.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__new_77_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___struct_Simple_wchar_t___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_154 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if   ( field!(this , size_).read() ) . wrapping_add ( n ) <= field!(this , next_resize_).read()   { ;
return ;
;
} let mut size : usize = ( field!(this , size_).read() ) . wrapping_add ( n ) ;
;
;
if (   field!(this , next_resize_).read() == 0_usize   ) && (   size < 11_usize   ) { size = 11_usize ;
} let mut needed : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
if   needed >= ( field!(this , bucket_count_).read() as f64 )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   count < ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize )   { count = ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( (link ).clone() ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > =   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__find_91_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___struct_Simple_wchar_t___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > =   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__new_77_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___struct_Simple_wchar_t____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_77_const_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___struct_Simple_wchar_t____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ >>, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___struct_Simple_wchar_t____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___struct_Simple_wchar_t___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_27 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __insert_all_80_const_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___struct_Simple_wchar_t____ptr ( this: LvalueRef<Self> , mut first : Ptr< std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ > , mut last : Ptr< std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) } ) ;
'loop_: while  { (first ).clone() } != { (last ).clone() }  { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::insert_41 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} ;
first . prefix_inc () ;
} } fn __count_90_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___struct_Simple_wchar_t___ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut link : Ptr< std___cpp2rust_hash_link > = (  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__find_91_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___struct_Simple_wchar_t___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   { std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { count . prefix_inc () ;
link = field!(link , next).cloned() ;
} return count ;
} fn __find_91_class_std_basic_string_wchar_t__struct_std_char_traits_wchar_t___struct_Simple_wchar_t___ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_107 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_75 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_88 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_155: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_156: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
pub struct std_unordered_set_std_basic_string_char___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_ , }
impl std_unordered_set_std_basic_string_char___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char___ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_set_std_basic_string_char___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_set_std_basic_string_char___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_13(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<Vec<i8>> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_basic_string_char__ >>, __a3: LvalueRef<Const<std_equal_to_std_basic_string_char__ >>, __a4: LvalueRef<Const<CxxAllocator<Vec<i8>> >>, ) { let __a0 = __a0.as_pointer(); let __a2 = __a2.const_cast(); let __a3 = __a3.const_cast(); let __a4 = __a4.const_cast(); std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_ , }
impl std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_13(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >>, __a3: LvalueRef<Const<std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >>, __a4: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> >>, ) { let __a0 = __a0.as_pointer(); let __a2 = __a2.const_cast(); let __a3 = __a3.const_cast(); let __a4 = __a4.const_cast(); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_ , }
impl std_unordered_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_13(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >>, __a3: LvalueRef<Const<std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >>, __a4: LvalueRef<Const<CxxAllocator<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__> >>, ) { let __a0 = __a0.as_pointer(); let __a2 = __a2.const_cast(); let __a3 = __a3.const_cast(); let __a4 = __a4.const_cast(); std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ , }
impl std_unordered_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_13(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, __a3: LvalueRef<Const<std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, __a4: LvalueRef<Const<CxxAllocator<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> >>, ) { let __a0 = __a0.as_pointer(); let __a2 = __a2.const_cast(); let __a3 = __a3.const_cast(); let __a4 = __a4.const_cast(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_ , }
impl std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_13(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ >>, __a3: LvalueRef<Const<std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ >>, __a4: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> >>, ) { let __a0 = __a0.as_pointer(); let __a2 = __a2.const_cast(); let __a3 = __a3.const_cast(); let __a4 = __a4.const_cast(); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_std_basic_string_char__std_char_traits_char___Simple_char____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_ , }
impl std_unordered_set_std_basic_string_char__std_char_traits_char___Simple_char____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_set_std_basic_string_char__std_char_traits_char___Simple_char____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_set_std_basic_string_char__std_char_traits_char___Simple_char____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_13(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<std_basic_string_char__std_char_traits_char___Simple_char__> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_basic_string_char__std_char_traits_char___Simple_char___ >>, __a3: LvalueRef<Const<std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char___ >>, __a4: LvalueRef<Const<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__> >>, ) { let __a0 = __a0.as_pointer(); let __a2 = __a2.const_cast(); let __a3 = __a3.const_cast(); let __a4 = __a4.const_cast(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_ , }
impl std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_13(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ >>, __a3: LvalueRef<Const<std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ >>, __a4: LvalueRef<Const<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> >>, ) { let __a0 = __a0.as_pointer(); let __a2 = __a2.const_cast(); let __a3 = __a3.const_cast(); let __a4 = __a4.const_cast(); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct Simple_char_ {}
impl Simple_char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_37: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<i8> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_37 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                n,
            )
        };
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i8>, mut n: usize) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_38: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<i8> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_38 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                (p).clone(),
                n,
            )
        };
    }
}
impl Default for Simple_char_ {
    fn default() -> Self {
        { Simple_char_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct Simple_wchar_t_ {}
impl Simple_wchar_t_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_39: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<i32> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_39 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                n,
            )
        };
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_40: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_40 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                (p).clone(),
                n,
            )
        };
    }
}
impl Default for Simple_wchar_t_ {
    fn default() -> Self {
        { Simple_wchar_t_ {} }
    }
}
pub fn test_164(a: ParameterObject<Vec<i8>>, b: ParameterObject<Vec<i8>>) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    object!(s,  std_unordered_set_std_basic_string_char___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char___  , |s| { temporary!(__tmp_42: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_41: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_43: Value<std_hash_std_basic_string_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_44: Value<std_equal_to_std_basic_string_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_45: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_set_std_basic_string_char___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_13(s.clone(), ParameterObject::bind(temporary!(__tmp_41 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_42 = Rc::new(RefCell::new(Box::<[_]>::from( [ (  *a.upgrade().deref()    ).clone() , (  *b.upgrade().deref()    ).clone() , (  *a.upgrade().deref()    ).clone() , ] ) ))).decay()  , 3) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_43 = Rc::new(RefCell::new(<std_hash_std_basic_string_char__ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_44 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_char__ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    {
        temporary!(__tmp_51: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_48 = {
                            ({
                                std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::size ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
                            }) as u64
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_48));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            std___cpp2rust_hash_table_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_basic_string_char____true_::count ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( (a ).clone() ) , )
                        }) as u64
                    },
                ) {
                    (__tmp_47, mut __tmp_49) => {
                        __tmp_47.with_mut(|__v: &mut Stream| __v.put(__tmp_49));
                        (__tmp_47).clone()
                    }
                },
                {
                    StringHash::hash(&(*a.upgrade().deref()))
                        == StringHash::hash(
                            &(*temporary!(
                                __tmp_51 = Rc::new(RefCell::new((*a.upgrade().deref()).clone()))
                            )
                            .upgrade()
                            .deref()),
                        )
                },
            ) {
                (__tmp_46, mut __tmp_50) => {
                    __tmp_46.with_mut(|__v: &mut Stream| __v.put(__tmp_50));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
}
pub fn test_165(
    a: ParameterObject<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    b: ParameterObject<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    object!(s,  std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____  , |s| { temporary!(__tmp_53: Value<Box<[ std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_52: Value<CxxInitializerList<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_54: Value<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_55: Value<std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_56: Value<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____::constructor_13(s.clone(), ParameterObject::bind(temporary!(__tmp_52 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_53, { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(__tmp_53.as_pointer().decay().offset(0), LvalueRef::bind((a ).clone() )) ;
std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(__tmp_53.as_pointer().decay().offset(1), LvalueRef::bind((b ).clone() )) ;
std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(__tmp_53.as_pointer().decay().offset(2), LvalueRef::bind((a ).clone() )) ;
} ).decay()  , 3) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_54 = Rc::new(RefCell::new(<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_55 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_56 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    {
        temporary!(__tmp_62: Value<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_63: Value<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_64: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_59 = {
                            ({
                                std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::size ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
                            }) as u64
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_59));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____true_::count ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( (a ).clone() ) , )
                        }) as u64
                    },
                ) {
                    (__tmp_58, mut __tmp_60) => {
                        __tmp_58.with_mut(|__v: &mut Stream| __v.put(__tmp_60));
                        (__tmp_58).clone()
                    }
                },
                {
                    ({
                        std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(temporary!(__tmp_62 = Rc::new(RefCell::new(<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >::default() )))) , LvalueRef ::bind ( (a ).clone() ) , )
                    }) == ({
                        let __object = temporary!(__tmp_63 = Rc::new(RefCell::new(<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >::default() )));
                        temporary!(__tmp_64, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(__tmp_64.as_pointer(), LvalueRef::bind((a ).clone() )) );
                        std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_64.as_pointer() ) , )
                    })
                },
            ) {
                (__tmp_57, mut __tmp_61) => {
                    __tmp_57.with_mut(|__v: &mut Stream| __v.put(__tmp_61));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
}
pub fn test_166(
    a: ParameterObject<
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
    >,
    b: ParameterObject<
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
    >,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    object!(s,  std_unordered_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____  , |s| { temporary!(__tmp_66: Value<Box<[ std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_65: Value<CxxInitializerList<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_67: Value<std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_68: Value<std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_69: Value<CxxAllocator<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____::constructor_13(s.clone(), ParameterObject::bind(temporary!(__tmp_65 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_66, { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_3(__tmp_66.as_pointer().decay().offset(0), LvalueRef::bind((a ).clone() )) ;
std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_3(__tmp_66.as_pointer().decay().offset(1), LvalueRef::bind((b ).clone() )) ;
std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_3(__tmp_66.as_pointer().decay().offset(2), LvalueRef::bind((a ).clone() )) ;
} ).decay()  , 3) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_67 = Rc::new(RefCell::new(<std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_68 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_69 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    {
        temporary!(__tmp_75: Value<std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_76: Value<std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_72 = {
                            ({
                                std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::size ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
                            }) as u64
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_72));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            std___cpp2rust_hash_table_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std___cpp2rust_key_of_set_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____true_::count ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( (a ).clone() ) , )
                        }) as u64
                    },
                ) {
                    (__tmp_71, mut __tmp_73) => {
                        __tmp_71.with_mut(|__v: &mut Stream| __v.put(__tmp_73));
                        (__tmp_71).clone()
                    }
                },
                {
                    ({
                        std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(temporary!(__tmp_75 = Rc::new(RefCell::new(<std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >::default() )))) , LvalueRef ::bind ( (a ).clone() ) , )
                    }) == ({
                        let __object = temporary!(__tmp_76 = Rc::new(RefCell::new(<std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >::default() )));
                        temporary!(__tmp_77, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_3(__tmp_77.as_pointer(), LvalueRef::bind((a ).clone() )) );
                        std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_77.as_pointer() ) , )
                    })
                },
            ) {
                (__tmp_70, mut __tmp_74) => {
                    __tmp_70.with_mut(|__v: &mut Stream| __v.put(__tmp_74));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
}
pub fn test_167(
    a: ParameterObject<
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
    >,
    b: ParameterObject<
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
    >,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    object!(s,  std_unordered_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  , |s| { temporary!(__tmp_79: Value<Box<[ std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_78: Value<CxxInitializerList<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_80: Value<std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_81: Value<std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_82: Value<CxxAllocator<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_13(s.clone(), ParameterObject::bind(temporary!(__tmp_78 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_79, { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(__tmp_79.as_pointer().decay().offset(0), LvalueRef::bind((a ).clone() )) ;
std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(__tmp_79.as_pointer().decay().offset(1), LvalueRef::bind((b ).clone() )) ;
std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(__tmp_79.as_pointer().decay().offset(2), LvalueRef::bind((a ).clone() )) ;
} ).decay()  , 3) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_80 = Rc::new(RefCell::new(<std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_81 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_82 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    {
        temporary!(__tmp_88: Value<std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_89: Value<std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_90: Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_85 = {
                            ({
                                std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::size ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
                            }) as u64
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_85));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::count ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( (a ).clone() ) , )
                        }) as u64
                    },
                ) {
                    (__tmp_84, mut __tmp_86) => {
                        __tmp_84.with_mut(|__v: &mut Stream| __v.put(__tmp_86));
                        (__tmp_84).clone()
                    }
                },
                {
                    ({
                        std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(temporary!(__tmp_88 = Rc::new(RefCell::new(<std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >::default() )))) , LvalueRef ::bind ( (a ).clone() ) , )
                    }) == ({
                        let __object = temporary!(__tmp_89 = Rc::new(RefCell::new(<std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >::default() )));
                        temporary!(__tmp_90, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(__tmp_90.as_pointer(), LvalueRef::bind((a ).clone() )) );
                        std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_90.as_pointer() ) , )
                    })
                },
            ) {
                (__tmp_83, mut __tmp_87) => {
                    __tmp_83.with_mut(|__v: &mut Stream| __v.put(__tmp_87));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
}
pub fn test_168(
    a: ParameterObject<
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__,
    >,
    b: ParameterObject<
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__,
    >,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    object!(s,  std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____  , |s| { temporary!(__tmp_92: Value<Box<[ std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_91: Value<CxxInitializerList<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_93: Value<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_94: Value<std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_95: Value<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____::constructor_13(s.clone(), ParameterObject::bind(temporary!(__tmp_91 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_92, { std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::constructor_3(__tmp_92.as_pointer().decay().offset(0), LvalueRef::bind((a ).clone() )) ;
std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::constructor_3(__tmp_92.as_pointer().decay().offset(1), LvalueRef::bind((b ).clone() )) ;
std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::constructor_3(__tmp_92.as_pointer().decay().offset(2), LvalueRef::bind((a ).clone() )) ;
} ).decay()  , 3) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_93 = Rc::new(RefCell::new(<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_94 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_95 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    {
        temporary!(__tmp_101: Value<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_102: Value<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_103: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_98 = {
                            ({
                                std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::size ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
                            }) as u64
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_98));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t_____true_::count ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( (a ).clone() ) , )
                        }) as u64
                    },
                ) {
                    (__tmp_97, mut __tmp_99) => {
                        __tmp_97.with_mut(|__v: &mut Stream| __v.put(__tmp_99));
                        (__tmp_97).clone()
                    }
                },
                {
                    ({
                        std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(temporary!(__tmp_101 = Rc::new(RefCell::new(<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ >::default() )))) , LvalueRef ::bind ( (a ).clone() ) , )
                    }) == ({
                        let __object = temporary!(__tmp_102 = Rc::new(RefCell::new(<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ >::default() )));
                        temporary!(__tmp_103, std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::constructor_3(__tmp_103.as_pointer(), LvalueRef::bind((a ).clone() )) );
                        std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_103.as_pointer() ) , )
                    })
                },
            ) {
                (__tmp_96, mut __tmp_100) => {
                    __tmp_96.with_mut(|__v: &mut Stream| __v.put(__tmp_100));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
}
pub fn test_169(
    a: ParameterObject<std_basic_string_char__std_char_traits_char___Simple_char__>,
    b: ParameterObject<std_basic_string_char__std_char_traits_char___Simple_char__>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    object!(s,  std_unordered_set_std_basic_string_char__std_char_traits_char___Simple_char____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____  , |s| { temporary!(__tmp_105: Value<Box<[ std_basic_string_char__std_char_traits_char___Simple_char__ ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_104: Value<CxxInitializerList<std_basic_string_char__std_char_traits_char___Simple_char__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_106: Value<std_hash_std_basic_string_char__std_char_traits_char___Simple_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_107: Value<std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_108: Value<CxxAllocator<std_basic_string_char__std_char_traits_char___Simple_char__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_set_std_basic_string_char__std_char_traits_char___Simple_char____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char____::constructor_13(s.clone(), ParameterObject::bind(temporary!(__tmp_104 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_105, { std_basic_string_char__std_char_traits_char___Simple_char__::constructor_3(__tmp_105.as_pointer().decay().offset(0), LvalueRef::bind((a ).clone() )) ;
std_basic_string_char__std_char_traits_char___Simple_char__::constructor_3(__tmp_105.as_pointer().decay().offset(1), LvalueRef::bind((b ).clone() )) ;
std_basic_string_char__std_char_traits_char___Simple_char__::constructor_3(__tmp_105.as_pointer().decay().offset(2), LvalueRef::bind((a ).clone() )) ;
} ).decay()  , 3) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_106 = Rc::new(RefCell::new(<std_hash_std_basic_string_char__std_char_traits_char___Simple_char___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_107 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_108 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    {
        temporary!(__tmp_114: Value<std_hash_std_basic_string_char__std_char_traits_char___Simple_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_115: Value<std_hash_std_basic_string_char__std_char_traits_char___Simple_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_116: Value<std_basic_string_char__std_char_traits_char___Simple_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_111 = {
                            ({
                                std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::size ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
                            }) as u64
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_111));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___Simple_char____std_basic_string_char__std_char_traits_char___Simple_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___Simple_char_____std_hash_std_basic_string_char__std_char_traits_char___Simple_char_____std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char_____std_allocator_std_basic_string_char__std_char_traits_char___Simple_char_____true_::count ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( (a ).clone() ) , )
                        }) as u64
                    },
                ) {
                    (__tmp_110, mut __tmp_112) => {
                        __tmp_110.with_mut(|__v: &mut Stream| __v.put(__tmp_112));
                        (__tmp_110).clone()
                    }
                },
                {
                    ({
                        std_hash_std_basic_string_char__std_char_traits_char___Simple_char___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(temporary!(__tmp_114 = Rc::new(RefCell::new(<std_hash_std_basic_string_char__std_char_traits_char___Simple_char___ >::default() )))) , LvalueRef ::bind ( (a ).clone() ) , )
                    }) == ({
                        let __object = temporary!(__tmp_115 = Rc::new(RefCell::new(<std_hash_std_basic_string_char__std_char_traits_char___Simple_char___ >::default() )));
                        temporary!(__tmp_116, std_basic_string_char__std_char_traits_char___Simple_char__::constructor_3(__tmp_116.as_pointer(), LvalueRef::bind((a ).clone() )) );
                        std_hash_std_basic_string_char__std_char_traits_char___Simple_char___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_116.as_pointer() ) , )
                    })
                },
            ) {
                (__tmp_109, mut __tmp_113) => {
                    __tmp_109.with_mut(|__v: &mut Stream| __v.put(__tmp_113));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
}
pub fn test_170(
    a: ParameterObject<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
    b: ParameterObject<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    object!(s,  std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____  , |s| { temporary!(__tmp_118: Value<Box<[ std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_117: Value<CxxInitializerList<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_119: Value<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_120: Value<std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_121: Value<CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____::constructor_13(s.clone(), ParameterObject::bind(temporary!(__tmp_117 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_118, { std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::constructor_3(__tmp_118.as_pointer().decay().offset(0), LvalueRef::bind((a ).clone() )) ;
std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::constructor_3(__tmp_118.as_pointer().decay().offset(1), LvalueRef::bind((b ).clone() )) ;
std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::constructor_3(__tmp_118.as_pointer().decay().offset(2), LvalueRef::bind((a ).clone() )) ;
} ).decay()  , 3) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_119 = Rc::new(RefCell::new(<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_120 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_121 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    {
        temporary!(__tmp_127: Value<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_128: Value<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_129: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_124 = {
                            ({
                                std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::size ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
                            }) as u64
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_124));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____std___cpp2rust_key_of_set_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____std_allocator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t_____true_::count ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( (a ).clone() ) , )
                        }) as u64
                    },
                ) {
                    (__tmp_123, mut __tmp_125) => {
                        __tmp_123.with_mut(|__v: &mut Stream| __v.put(__tmp_125));
                        (__tmp_123).clone()
                    }
                },
                {
                    ({
                        std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(temporary!(__tmp_127 = Rc::new(RefCell::new(<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ >::default() )))) , LvalueRef ::bind ( (a ).clone() ) , )
                    }) == ({
                        let __object = temporary!(__tmp_128 = Rc::new(RefCell::new(<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ >::default() )));
                        temporary!(__tmp_129, std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::constructor_3(__tmp_129.as_pointer(), LvalueRef::bind((a ).clone() )) );
                        std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_129.as_pointer() ) , )
                    })
                },
            ) {
                (__tmp_122, mut __tmp_126) => {
                    __tmp_122.with_mut(|__v: &mut Stream| __v.put(__tmp_126));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_130: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_131: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_130 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            temporary!(
                __tmp_131 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            test_164(
                ParameterObject::bind(__tmp_130.as_pointer()),
                ParameterObject::bind(__tmp_131.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_133: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_132: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_135: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_134: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_132, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_132.as_pointer(), Ptr::<i32 >::from_string_literal(&[97 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_133 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
            temporary!(__tmp_134, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_134.as_pointer(), Ptr::<i32 >::from_string_literal(&[98 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_135 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
            test_165(
                ParameterObject::bind(__tmp_132.as_pointer()),
                ParameterObject::bind(__tmp_134.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_137: Value<CxxAllocator<u16> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_136: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_139: Value<CxxAllocator<u16> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_138: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_136, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_10(__tmp_136.as_pointer(), Ptr::<u16 >::from_string_literal(&[97 as u16 , 0 as u16 , ] ) , LvalueRef::bind(temporary!(__tmp_137 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
            temporary!(__tmp_138, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_10(__tmp_138.as_pointer(), Ptr::<u16 >::from_string_literal(&[98 as u16 , 0 as u16 , ] ) , LvalueRef::bind(temporary!(__tmp_139 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
            test_166(
                ParameterObject::bind(__tmp_136.as_pointer()),
                ParameterObject::bind(__tmp_138.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_141: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_140: Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_143: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_142: Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_140, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__tmp_140.as_pointer(), Ptr::<i8 >::from_string_literal(b"a" ) , LvalueRef::bind(temporary!(__tmp_141 = Rc::new(RefCell::new(<std_pmr_polymorphic_allocator_char_ >::default() ))) )) );
            temporary!(__tmp_142, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__tmp_142.as_pointer(), Ptr::<i8 >::from_string_literal(b"b" ) , LvalueRef::bind(temporary!(__tmp_143 = Rc::new(RefCell::new(<std_pmr_polymorphic_allocator_char_ >::default() ))) )) );
            test_167(
                ParameterObject::bind(__tmp_140.as_pointer()),
                ParameterObject::bind(__tmp_142.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_145: Value<std_pmr_polymorphic_allocator_wchar_t_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_144: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_147: Value<std_pmr_polymorphic_allocator_wchar_t_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_146: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_144, std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::constructor_10(__tmp_144.as_pointer(), Ptr::<i32 >::from_string_literal(&[97 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_145 = Rc::new(RefCell::new(<std_pmr_polymorphic_allocator_wchar_t_ >::default() ))) )) );
            temporary!(__tmp_146, std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__::constructor_10(__tmp_146.as_pointer(), Ptr::<i32 >::from_string_literal(&[98 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_147 = Rc::new(RefCell::new(<std_pmr_polymorphic_allocator_wchar_t_ >::default() ))) )) );
            test_168(
                ParameterObject::bind(__tmp_144.as_pointer()),
                ParameterObject::bind(__tmp_146.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_149: Value<Simple_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_148: Value<std_basic_string_char__std_char_traits_char___Simple_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_151: Value<Simple_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_150: Value<std_basic_string_char__std_char_traits_char___Simple_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_148,
                std_basic_string_char__std_char_traits_char___Simple_char__::constructor_10(
                    __tmp_148.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"a"),
                    LvalueRef::bind(temporary!(
                        __tmp_149 = Rc::new(RefCell::new(<Simple_char_>::default()))
                    ))
                )
            );
            temporary!(
                __tmp_150,
                std_basic_string_char__std_char_traits_char___Simple_char__::constructor_10(
                    __tmp_150.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"b"),
                    LvalueRef::bind(temporary!(
                        __tmp_151 = Rc::new(RefCell::new(<Simple_char_>::default()))
                    ))
                )
            );
            test_169(
                ParameterObject::bind(__tmp_148.as_pointer()),
                ParameterObject::bind(__tmp_150.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_153: Value<Simple_wchar_t_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_152: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_155: Value<Simple_wchar_t_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_154: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_152, std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::constructor_10(__tmp_152.as_pointer(), Ptr::<i32 >::from_string_literal(&[97 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_153 = Rc::new(RefCell::new(<Simple_wchar_t_ >::default() ))) )) );
            temporary!(__tmp_154, std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__::constructor_10(__tmp_154.as_pointer(), Ptr::<i32 >::from_string_literal(&[98 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_155 = Rc::new(RefCell::new(<Simple_wchar_t_ >::default() ))) )) );
            test_170(
                ParameterObject::bind(__tmp_152.as_pointer()),
                ParameterObject::bind(__tmp_154.as_pointer()),
            )
        }
    };
    0
}
pub fn allocator_traits_allocate_117(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_wchar_t_>,
    mut size: usize,
) -> Ptr<i32> {
    let allocator = allocator.as_pointer();
    return {
        std_pmr_polymorphic_allocator_wchar_t_::allocate(LvalueRef::bind((allocator).clone()), size)
    };
}
pub fn allocator_traits_allocate_122(
    allocator: LvalueRef<Simple_wchar_t_>,
    mut size: usize,
) -> Ptr<i32> {
    let allocator = allocator.as_pointer();
    return { Simple_wchar_t_::allocate(LvalueRef::bind((allocator).clone()), size) };
}
pub fn allocator_traits_allocate_133(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut size: usize,
) -> Ptr<i8> {
    let allocator = allocator.as_pointer();
    return {
        std_pmr_polymorphic_allocator_char_::allocate(LvalueRef::bind((allocator).clone()), size)
    };
}
pub fn allocator_traits_allocate_138(
    allocator: LvalueRef<Simple_char_>,
    mut size: usize,
) -> Ptr<i8> {
    let allocator = allocator.as_pointer();
    return { Simple_char_::allocate(LvalueRef::bind((allocator).clone()), size) };
}
pub fn allocator_traits_deallocate_119(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_wchar_t_>,
    mut pointer: Ptr<i32>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    {
        std_pmr_polymorphic_allocator_wchar_t_::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    };
}
pub fn allocator_traits_deallocate_124(
    allocator: LvalueRef<Simple_wchar_t_>,
    mut pointer: Ptr<i32>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    {
        Simple_wchar_t_::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    };
}
pub fn allocator_traits_deallocate_135(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut pointer: Ptr<i8>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    {
        std_pmr_polymorphic_allocator_char_::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    };
}
pub fn allocator_traits_deallocate_140(
    allocator: LvalueRef<Simple_char_>,
    mut pointer: Ptr<i8>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    {
        Simple_char_::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    };
}
pub fn __allocator_construct_171(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_wchar_t_>,
    mut object: Ptr<i32>,
) {
    let allocator = allocator.as_pointer();
    {
        std_pmr_polymorphic_allocator_wchar_t_::construct_8_wchar_t(
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    };
}
pub fn __allocator_construct_172(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut object: Ptr<i8>,
) {
    let allocator = allocator.as_pointer();
    {
        std_pmr_polymorphic_allocator_char_::construct_8_char(
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    };
}
pub fn __allocator_construct_173(
    mut _a0: i64,
    _a1: LvalueRef<Simple_wchar_t_>,
    mut object: Ptr<i32>,
) {
    let _a1 = _a1.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(0_i32);
        __p
    };
}
pub fn __allocator_construct_174(mut _a0: i64, _a1: LvalueRef<Simple_char_>, mut object: Ptr<i8>) {
    let _a1 = _a1.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i8>();
        (__p.clone()).write(0_i8);
        __p
    };
}
pub fn allocator_traits_construct_118(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_wchar_t_>,
    mut object: Ptr<i32>,
) {
    let allocator = allocator.as_pointer();
    {
        __allocator_construct_171(0, LvalueRef::bind((allocator).clone()), (object).clone())
    };
}
pub fn allocator_traits_construct_123(allocator: LvalueRef<Simple_wchar_t_>, mut object: Ptr<i32>) {
    let allocator = allocator.as_pointer();
    {
        __allocator_construct_173(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    };
}
pub fn allocator_traits_construct_134(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut object: Ptr<i8>,
) {
    let allocator = allocator.as_pointer();
    {
        __allocator_construct_172(0, LvalueRef::bind((allocator).clone()), (object).clone())
    };
}
pub fn allocator_traits_construct_139(allocator: LvalueRef<Simple_char_>, mut object: Ptr<i8>) {
    let allocator = allocator.as_pointer();
    {
        __allocator_construct_174(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    };
}
pub fn char_traits_eq_113(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
pub fn char_traits_eq_127(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_eq_131(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_lt_114(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { a.read() } < { b.read() };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_lt_128(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { (a.read()) as i32 } < { (b.read()) as i32 };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_lt_132(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { ((a.read()) as u8) as i32 } < { ((b.read()) as u8) as i32 };
    }
    panic!("ub: non-void function does not return a value")
}
impl Cpp17Allocator for std_pmr_polymorphic_allocator_char_ {
    type ValueType = i8;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<i8> {
        let a = a.as_pointer();
        { Self::allocate(LvalueRef::bind((a).clone()), n) }
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i8>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        __return
            .write({ Self::select_on_container_copy_construction(LvalueRef::bind((a).clone())) });
    }
}
impl Cpp17Allocator for std_pmr_polymorphic_allocator_wchar_t_ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<i32> {
        let a = a.as_pointer();
        { Self::allocate(LvalueRef::bind((a).clone()), n) }
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i32>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        __return
            .write({ Self::select_on_container_copy_construction(LvalueRef::bind((a).clone())) });
    }
}
impl Cpp17Allocator for Simple_char_ {
    type ValueType = i8;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = TrueType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<i8> {
        let a = a.as_pointer();
        { Self::allocate(LvalueRef::bind((a).clone()), n) }
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i8>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Cpp17Allocator for Simple_wchar_t_ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = TrueType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<i32> {
        let a = a.as_pointer();
        { Self::allocate(LvalueRef::bind((a).clone()), n) }
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i32>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_basic_string_char___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_basic_string_char___true_
{
    type IndirectionResult = LvalueRef<Const<Vec<i8>>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_basic_string_char___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_basic_string_char___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { type IndirectionResult = LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >> { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { type IndirectionResult = LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >> { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { type IndirectionResult = LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >> { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { type IndirectionResult = LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >>; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t__ >> { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ { type IndirectionResult = LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__ >>; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<std_basic_string_char__std_char_traits_char___Simple_char__ >> { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { type IndirectionResult = LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ >>; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t__ >> { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_basic_string_char__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_basic_string_char__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_equal_to_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t___ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std_hash_std_basic_string_char__std_char_traits_char___Simple_char___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_equal_to_std_basic_string_char__std_char_traits_char___Simple_char___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_pmr_polymorphic_allocator_char_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_pmr_polymorphic_allocator_wchar_t_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Simple_char_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Simple_wchar_t_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_basic_string_char___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_pmr_polymorphic_allocator_char_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_pmr_polymorphic_allocator_wchar_t_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Simple_char_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Simple_wchar_t_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_basic_string_char___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____true_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____true_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___std_pmr_polymorphic_allocator_wchar_t____true_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___Simple_char____true_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_basic_string_wchar_t__std_char_traits_wchar_t___Simple_wchar_t____true_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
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
    let _ = in_place_index_6.with(|_| ());
    let _ = npos_111.with(|_| ());
    let _ = npos_115.with(|_| ());
    let _ = npos_120.with(|_| ());
    let _ = npos_125.with(|_| ());
    let _ = npos_129.with(|_| ());
    let _ = npos_136.with(|_| ());
    let _ = __is_ratio_v_150.with(|_| ());
    let _ = __is_ratio_v_151.with(|_| ());
    let _ = __is_ratio_v_152.with(|_| ());
}
