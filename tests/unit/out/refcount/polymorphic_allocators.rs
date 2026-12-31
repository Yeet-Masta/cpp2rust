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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_exception> for std_bad_alloc {
    fn upcast(__p: Ptr<std_bad_alloc>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_alloc> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_alloc> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
        })
    }
}
impl Polymorphic for std_bad_alloc {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_alloc>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
impl Upcast<std_bad_alloc> for std_bad_array_new_length {
    fn upcast(__p: Ptr<std_bad_array_new_length>) -> Ptr<std_bad_alloc> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_array_new_length> for std_bad_alloc {
    fn downcast(__p: Ptr<std_bad_alloc>) -> Ptr<std_bad_array_new_length> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                std_bad_array_new_length,
                __base
            ))
        })
    }
}
impl Upcast<std_exception> for std_bad_array_new_length {
    fn upcast(__p: Ptr<std_bad_array_new_length>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_bad_array_new_length> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_array_new_length> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ))
        })
    }
}
impl Polymorphic for std_bad_array_new_length {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_array_new_length>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false__ { type DifferenceType = isize ; type ValueType = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ; type Pointer = Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > ; type Reference = LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true__ { type DifferenceType = isize ; type ValueType = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ; type Pointer = Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > ; type Reference = LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) ; type Pointer = Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > ; type Reference = LvalueRef<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) ; type Pointer = Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > ; type Reference = LvalueRef<Const<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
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
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_piecewise_construct_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
libcc2rs::shared_static!(
    pub static allocator_arg_0: Value<std_allocator_arg_t> =
        Rc::new(RefCell::new(<std_allocator_arg_t>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{}
impl std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub fn get ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) -> LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >> { let allocator = allocator.const_cast(); return LvalueRef ::bind ( (allocator ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____
{}
impl std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { pub fn get ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) -> LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >> { let allocator = allocator.const_cast(); return LvalueRef ::bind ( (allocator ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___
{}
impl std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { pub fn get ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, ) -> LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >> { let allocator = allocator.const_cast(); return LvalueRef ::bind ( (allocator ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__ {}
impl std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__ {
    pub fn get(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) -> LvalueRef<Const<std_pmr_polymorphic_allocator_int_>> {
        let allocator = allocator.const_cast();
        return LvalueRef::bind((allocator).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__int___
{}
impl std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__int___ {
    pub fn get(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    ) -> LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>> {
        let allocator = allocator.const_cast();
        return LvalueRef::bind((allocator).clone());
    }
}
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
pub struct std___cpp2rust_using_allocator_int_ {}
impl std___cpp2rust_using_allocator_int_ {
    pub fn make_1_class_std_pmr_polymorphic_allocator_int__const_int_ref(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
        args: LvalueRef<Const<i32>>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        {
            return (args.read());
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_pmr_polymorphic_allocator_int__int(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        {
            return (args.read());
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        {
            return (args.read());
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
        args: RvalueRef<Const<i32>>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        {
            return (args.read());
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int___(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        {
            return 0_i32;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_ref(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        args: LvalueRef<Const<i32>>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        {
            return (args.read());
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int___(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        {
            return 0_i32;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_ref(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
        args: LvalueRef<Const<i32>>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        {
            return (args.read());
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        args: RvalueRef<Const<i32>>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        {
            return (args.read());
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____int(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        {
            return (args.read());
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____int_ref(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
        args: LvalueRef<i32>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        {
            return (args.read());
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____int(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        {
            return (args.read());
        }
        panic!("ub: non-void function does not return a value")
    }
}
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
pub struct std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{}
impl std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub fn make_1_class_std_pmr_polymorphic_allocator_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______const_char__ref_arr47arr ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, args : Ptr< i8 > , ) { let allocator = allocator.const_cast(); { { { temporary!(__tmp_0: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__return.clone(), (args ).clone() , LvalueRef::bind(temporary!(__tmp_0, std_pmr_polymorphic_allocator_char_::constructor_4_1(__tmp_0.as_pointer(), LvalueRef::bind((allocator ).clone() )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) { let allocator = allocator.const_cast(); let args = args.const_cast(); { { { temporary!(__tmp_1: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_5(__return.clone(), LvalueRef::bind((args ).clone() ), LvalueRef::bind(temporary!(__tmp_1, std_pmr_polymorphic_allocator_char_::constructor_4_1(__tmp_1.as_pointer(), LvalueRef::bind((allocator ).clone() )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_______ ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let allocator = allocator.const_cast(); { { { temporary!(__tmp_2: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(__return.clone(), LvalueRef::bind(temporary!(__tmp_2, std_pmr_polymorphic_allocator_char_::constructor_4_2(__tmp_2.as_pointer(), LvalueRef::bind((allocator ).clone() )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_char__ref_arr4arr ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args : Ptr< i8 > , ) { let allocator = allocator.const_cast(); { { { temporary!(__tmp_3: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__return.clone(), (args ).clone() , LvalueRef::bind(temporary!(__tmp_3, std_pmr_polymorphic_allocator_char_::constructor_4_2(__tmp_3.as_pointer(), LvalueRef::bind((allocator ).clone() )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_char__ref_arr6arr ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args : Ptr< i8 > , ) { let allocator = allocator.const_cast(); { { { temporary!(__tmp_4: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__return.clone(), (args ).clone() , LvalueRef::bind(temporary!(__tmp_4, std_pmr_polymorphic_allocator_char_::constructor_4_2(__tmp_4.as_pointer(), LvalueRef::bind((allocator ).clone() )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = allocator.const_cast(); let args = args.as_pointer(); { { { temporary!(__tmp_5: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_6(__return.clone(), RvalueRef::bind((args ).clone() ), LvalueRef::bind(temporary!(__tmp_5, std_pmr_polymorphic_allocator_char_::constructor_4_2(__tmp_5.as_pointer(), LvalueRef::bind((allocator ).clone() )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = allocator.const_cast(); let args = args.as_pointer(); { { { temporary!(__tmp_6: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_6(__return.clone(), RvalueRef::bind((args ).clone() ), LvalueRef::bind(temporary!(__tmp_6, std_pmr_polymorphic_allocator_char_::constructor_4_3(__tmp_6.as_pointer(), LvalueRef::bind((allocator ).clone() )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______const_char__ref_arr35arr ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, args : Ptr< i8 > , ) { let allocator = allocator.const_cast(); { { { temporary!(__tmp_7: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__return.clone(), (args ).clone() , LvalueRef::bind(temporary!(__tmp_7, std_pmr_polymorphic_allocator_char_::constructor_4_1(__tmp_7.as_pointer(), LvalueRef::bind((allocator ).clone() )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, args: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = allocator.const_cast(); let args = args.as_pointer(); { { { temporary!(__tmp_8: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_6(__return.clone(), RvalueRef::bind((args ).clone() ), LvalueRef::bind(temporary!(__tmp_8, std_pmr_polymorphic_allocator_char_::constructor_4_1(__tmp_8.as_pointer(), LvalueRef::bind((allocator ).clone() )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) { let allocator = allocator.const_cast(); let args = args.const_cast(); { { { temporary!(__tmp_9: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_5(__return.clone(), LvalueRef::bind((args ).clone() ), LvalueRef::bind(temporary!(__tmp_9, std_pmr_polymorphic_allocator_char_::constructor_4_2(__tmp_9.as_pointer(), LvalueRef::bind((allocator ).clone() )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) { let allocator = allocator.const_cast(); let args = args.const_cast(); { { { temporary!(__tmp_10: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_5(__return.clone(), LvalueRef::bind((args ).clone() ), LvalueRef::bind(temporary!(__tmp_10, std_pmr_polymorphic_allocator_char_::constructor_4_3(__tmp_10.as_pointer(), LvalueRef::bind((allocator ).clone() )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args: RvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) { let allocator = allocator.const_cast(); let args = args.const_cast(); { { { temporary!(__tmp_11: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_5(__return.clone(), LvalueRef::bind((args ).clone() ), LvalueRef::bind(temporary!(__tmp_11, std_pmr_polymorphic_allocator_char_::constructor_4_3(__tmp_11.as_pointer(), LvalueRef::bind((allocator ).clone() )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{}
impl std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub fn make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, first: RvalueRef<Const<i32 >>, second: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = allocator.const_cast(); let first = first.const_cast(); let second = second.as_pointer(); { ((__return.clone()).with(|__p| __p.0.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (first ).clone() ) , ) } ) ) ;
( { std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( (__return.clone()).with(|__p| __p.1.as_pointer()) , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (second ).clone() ) , ) } ) ;
} ;
return ;
;
} pub fn make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_ref_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( __return: Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, first: LvalueRef<Const<i32 >>, second: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) { let allocator = allocator.const_cast(); let first = first.const_cast(); let second = second.const_cast(); { ((__return.clone()).with(|__p| __p.0.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_ref ( LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (first ).clone() ) , ) } ) ) ;
( { std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( (__return.clone()).with(|__p| __p.1.as_pointer()) , LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (second ).clone() ) , ) } ) ;
} ;
return ;
;
} pub fn make_3_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, value: LvalueRef<Const<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) >>, ) { let allocator = allocator.const_cast(); let value = value.const_cast(); ( { std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_ref_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( __return.clone() , LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( { ((*value.upgrade().deref()) ).0 .as_pointer()  } ) , LvalueRef ::bind ( { ((*value.upgrade().deref()) ).1 .as_pointer()  } ) , ) } ) ;
return ;
;
} pub fn make_5_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, value: RvalueRef<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) >, ) { let allocator = allocator.const_cast(); let value = value.as_pointer(); ( { std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return.clone() , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( { ((*value.upgrade().deref()) ).0 .as_pointer()  } ) , RvalueRef ::bind ( { ((*value.upgrade().deref()) ).1 .as_pointer()  } ) , ) } ) ;
return ;
;
} pub fn make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int ( __return: Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, mut _a1 : std___cpp2rust_mapped , key: RvalueRef<i32 >, ) { let allocator = allocator.const_cast(); let key = key.as_pointer(); { ((__return.clone()).with(|__p| __p.0.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
( { std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_______ ( (__return.clone()).with(|__p| __p.1.as_pointer()) , LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ;
} ;
return ;
;
} pub fn make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int_const_char__ref_arr4arr ( __return: Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, mut _a1 : std___cpp2rust_mapped , key: RvalueRef<i32 >, args : Ptr< i8 > , ) { let allocator = allocator.const_cast(); let key = key.as_pointer(); { ((__return.clone()).with(|__p| __p.0.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
( { std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_char__ref_arr4arr ( (__return.clone()).with(|__p| __p.1.as_pointer()) , LvalueRef ::bind ( (allocator ).clone() ) , (args ).clone() , ) } ) ;
} ;
return ;
;
} pub fn make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int_const_char__ref_arr6arr ( __return: Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, mut _a1 : std___cpp2rust_mapped , key: RvalueRef<i32 >, args : Ptr< i8 > , ) { let allocator = allocator.const_cast(); let key = key.as_pointer(); { ((__return.clone()).with(|__p| __p.0.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
( { std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_char__ref_arr6arr ( (__return.clone()).with(|__p| __p.1.as_pointer()) , LvalueRef ::bind ( (allocator ).clone() ) , (args ).clone() , ) } ) ;
} ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_using_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__
{}
impl std___cpp2rust_using_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { pub fn make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref_int_ref ( __return: Ptr< (Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, first: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, second: LvalueRef<i32 >, ) { let allocator = allocator.const_cast(); let first = first.const_cast(); let second = second.as_pointer(); { ( { std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( (__return.clone()).with(|__p| __p.0.as_pointer()) , LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (first ).clone() ) , ) } ) ;
((__return.clone()).with(|__p| __p.1.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____int_ref ( LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (second ).clone() ) , ) } ) ) ;
} ;
return ;
;
} pub fn make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____int ( __return: Ptr< (Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, first: RvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, second: RvalueRef<i32 >, ) { let allocator = allocator.const_cast(); let first = first.const_cast(); let second = second.as_pointer(); { ( { std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( (__return.clone()).with(|__p| __p.0.as_pointer()) , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (first ).clone() ) , ) } ) ;
((__return.clone()).with(|__p| __p.1.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (second ).clone() ) , ) } ) ) ;
} ;
return ;
;
} pub fn make_4_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____int ( __return: Ptr< (Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, value: LvalueRef<(Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) >, ) { let allocator = allocator.const_cast(); let value = value.as_pointer(); ( { std___cpp2rust_using_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref_int_ref ( __return.clone() , LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( { ((*value.upgrade().deref()) ).0 .as_pointer()  } ) , LvalueRef ::bind ( { ((*value.upgrade().deref()) ).1 .as_pointer()  } ) , ) } ) ;
return ;
;
} pub fn make_5_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____int ( __return: Ptr< (Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, value: RvalueRef<(Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) >, ) { let allocator = allocator.const_cast(); let value = value.as_pointer(); ( { std___cpp2rust_using_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____int ( __return.clone() , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( { ((*value.upgrade().deref()) ).0 .as_pointer()  } ) , RvalueRef ::bind ( { ((*value.upgrade().deref()) ).1 .as_pointer()  } ) , ) } ) ;
return ;
;
} pub fn make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: Ptr< (Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, mut _a1 : std___cpp2rust_mapped , key: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = allocator.const_cast(); let key = key.as_pointer(); { ( { std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( (__return.clone()).with(|__p| __p.0.as_pointer()) , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
((__return.clone()).with(|__p| __p.1.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int___ ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ) ;
} ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_using_allocator_std_pair_const_int__int__ {}
impl std___cpp2rust_using_allocator_std_pair_const_int__int__ {
    pub fn make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_ref_const_int_ref(
        __return: Ptr<(Value<i32>, Value<i32>)>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        first: LvalueRef<Const<i32>>,
        second: LvalueRef<Const<i32>>,
    ) {
        let allocator = allocator.const_cast();
        let first = first.const_cast();
        let second = second.const_cast();
        {
            ((__return.clone()).with(|__p| __p.0.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_ref ( LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (first ).clone() ) , ) } ) ) ;
            ((__return.clone()).with(|__p| __p.1.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_ref ( LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (second ).clone() ) , ) } ) ) ;
        };
        return;
    }
    pub fn make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_int(
        __return: Ptr<(Value<i32>, Value<i32>)>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        first: RvalueRef<Const<i32>>,
        second: RvalueRef<i32>,
    ) {
        let allocator = allocator.const_cast();
        let first = first.const_cast();
        let second = second.as_pointer();
        {
            ((__return.clone()).with(|__p| __p.0.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (first ).clone() ) , ) } ) ) ;
            ((__return.clone()).with(|__p| __p.1.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (second ).clone() ) , ) } ) ) ;
        };
        return;
    }
    pub fn make_3_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_int(
        __return: Ptr<(Value<i32>, Value<i32>)>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        value: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
    ) {
        let allocator = allocator.const_cast();
        let value = value.const_cast();
        ({
            std___cpp2rust_using_allocator_std_pair_const_int__int__::make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_ref_const_int_ref ( __return.clone() , LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( { ((*value.upgrade().deref()) ).0 .as_pointer()  } ) , LvalueRef ::bind ( { ((*value.upgrade().deref()) ).1 .as_pointer()  } ) , )
        });
        return;
    }
    pub fn make_5_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_int(
        __return: Ptr<(Value<i32>, Value<i32>)>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        value: RvalueRef<(Value<i32>, Value<i32>)>,
    ) {
        let allocator = allocator.const_cast();
        let value = value.as_pointer();
        ({
            std___cpp2rust_using_allocator_std_pair_const_int__int__::make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_int ( __return.clone() , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( { ((*value.upgrade().deref()) ).0 .as_pointer()  } ) , RvalueRef ::bind ( { ((*value.upgrade().deref()) ).1 .as_pointer()  } ) , )
        });
        return;
    }
    pub fn make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_ref(
        __return: Ptr<(Value<i32>, Value<i32>)>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        mut _a1: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let allocator = allocator.const_cast();
        let key = key.const_cast();
        {
            ((__return.clone()).with(|__p| __p.0.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_ref ( LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
            ((__return.clone()).with(|__p| __p.1.as_pointer())).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int___ ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ) ;
        };
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, CopyAssignable, MoveAssignable)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { #[offset(0)] #[byte_size(8)] pub allocator : std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , #[offset(8)] #[byte_size(8)] pub object : Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , }
impl std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let other = other.const_cast(); std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_4_1(field_ptr!(this, allocator), LvalueRef::bind((other ).clone() )) ;
field!(this, object).write(( { allocator_traits_allocate_1 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , 1_usize , ) } ) ); } pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > { let this = this.as_pointer(); let mut released : Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > = this .with(|__s| __s . object .clone()) ;
;
;
field!(this , object) .write( Ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>::null() ) ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . object .clone()) ).is_null() ) { ( { allocator_traits_deallocate_2 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , this .with(|__s| __s . object .clone()) , 1_usize , ) } ) ;
} } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, CopyAssignable, MoveAssignable)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { #[offset(0)] #[byte_size(8)] pub allocator : std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ , #[offset(8)] #[byte_size(8)] pub object : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > , }
impl std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { pub  fn constructor_1(this: Ptr<Self>, other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let other = other.const_cast(); std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_4_1(field_ptr!(this, allocator), LvalueRef::bind((other ).clone() )) ;
field!(this, object).write(( { allocator_traits_allocate_3 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , 1_usize , ) } ) ); } pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > { let this = this.as_pointer(); let mut released : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > = this .with(|__s| __s . object .clone()) ;
;
;
field!(this , object) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>::null() ) ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . object .clone()) ).is_null() ) { ( { allocator_traits_deallocate_4 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , this .with(|__s| __s . object .clone()) , 1_usize , ) } ) ;
} } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, CopyAssignable, MoveAssignable)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { #[offset(0)] #[byte_size(8)] pub allocator : std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ , #[offset(8)] #[byte_size(8)] pub object : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > , }
impl std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, ) { let other = other.const_cast(); std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::constructor_4_1(field_ptr!(this, allocator), LvalueRef::bind((other ).clone() )) ;
field!(this, object).write(( { allocator_traits_allocate_5 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , 1_usize , ) } ) ); } pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > { let this = this.as_pointer(); let mut released : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > = this .with(|__s| __s . object .clone()) ;
;
;
field!(this , object) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>::null() ) ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . object .clone()) ).is_null() ) { ( { allocator_traits_deallocate_6 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , this .with(|__s| __s . object .clone()) , 1_usize , ) } ) ;
} } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, CopyAssignable, MoveAssignable)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_int__std_pmr_polymorphic_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub allocator: std_pmr_polymorphic_allocator_int_,
    #[offset(8)]
    #[byte_size(8)]
    pub object: Ptr<i32>,
}
impl std___cpp2rust_allocation_int__std_pmr_polymorphic_allocator_int__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let other = other.const_cast();
        field!(this, allocator).write(other.read());
        field!(this, object).write(
            ({
                allocator_traits_allocate_7(LvalueRef::bind(field_ptr!(this, allocator)), 1_usize)
            }),
        );
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut released: Ptr<i32> = this.with(|__s| __s.object.clone());
        field!(this, object).write(Ptr::<i32>::null());
        return released;
    }
}
impl Destructible for std___cpp2rust_allocation_int__std_pmr_polymorphic_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.object.clone())).is_null()) {
            ({
                allocator_traits_deallocate_8(
                    LvalueRef::bind(field_ptr!(this, allocator)),
                    this.with(|__s| __s.object.clone()),
                    1_usize,
                )
            });
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, CopyAssignable, MoveAssignable)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_tree_node_int___std_pmr_polymorphic_allocator_int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub allocator: std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__,
    #[offset(8)]
    #[byte_size(8)]
    pub object: Ptr<std___cpp2rust_tree_node_int_>,
}
impl std___cpp2rust_allocation_std___cpp2rust_tree_node_int___std_pmr_polymorphic_allocator_int__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let other = other.const_cast();
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__::constructor_4_1(
            field_ptr!(this, allocator),
            LvalueRef::bind((other).clone()),
        );
        field!(this, object).write(
            ({
                allocator_traits_allocate_9(LvalueRef::bind(field_ptr!(this, allocator)), 1_usize)
            }),
        );
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std___cpp2rust_tree_node_int_> {
        let this = this.as_pointer();
        let mut released: Ptr<std___cpp2rust_tree_node_int_> = this.with(|__s| __s.object.clone());
        field!(this, object).write(Ptr::<std___cpp2rust_tree_node_int_>::null());
        return released;
    }
}
impl Destructible
    for std___cpp2rust_allocation_std___cpp2rust_tree_node_int___std_pmr_polymorphic_allocator_int__
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.object.clone())).is_null()) {
            ({
                allocator_traits_deallocate_10(
                    LvalueRef::bind(field_ptr!(this, allocator)),
                    this.with(|__s| __s.object.clone()),
                    1_usize,
                )
            });
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, CopyAssignable, MoveAssignable)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_forward_node_int___std_pmr_polymorphic_allocator_int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub allocator: std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__,
    #[offset(8)]
    #[byte_size(8)]
    pub object: Ptr<std___cpp2rust_forward_node_int_>,
}
impl
    std___cpp2rust_allocation_std___cpp2rust_forward_node_int___std_pmr_polymorphic_allocator_int__
{
    pub fn constructor_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let other = other.const_cast();
        std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__::constructor_4_1(
            field_ptr!(this, allocator),
            LvalueRef::bind((other).clone()),
        );
        field!(this, object).write(
            ({
                allocator_traits_allocate_11(LvalueRef::bind(field_ptr!(this, allocator)), 1_usize)
            }),
        );
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std___cpp2rust_forward_node_int_> {
        let this = this.as_pointer();
        let mut released: Ptr<std___cpp2rust_forward_node_int_> =
            this.with(|__s| __s.object.clone());
        field!(this, object).write(Ptr::<std___cpp2rust_forward_node_int_>::null());
        return released;
    }
}
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_forward_node_int___std_pmr_polymorphic_allocator_int__ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . object .clone()) ).is_null() ) { ( { allocator_traits_deallocate_12 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , this .with(|__s| __s . object .clone()) , 1_usize , ) } ) ;
} } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, CopyAssignable, MoveAssignable)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_list_node_int___std_pmr_polymorphic_allocator_int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub allocator: std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__,
    #[offset(8)]
    #[byte_size(8)]
    pub object: Ptr<std___cpp2rust_list_node_int_>,
}
impl std___cpp2rust_allocation_std___cpp2rust_list_node_int___std_pmr_polymorphic_allocator_int__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let other = other.const_cast();
        std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__::constructor_4_1(
            field_ptr!(this, allocator),
            LvalueRef::bind((other).clone()),
        );
        field!(this, object).write(
            ({
                allocator_traits_allocate_13(LvalueRef::bind(field_ptr!(this, allocator)), 1_usize)
            }),
        );
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let mut released: Ptr<std___cpp2rust_list_node_int_> = this.with(|__s| __s.object.clone());
        field!(this, object).write(Ptr::<std___cpp2rust_list_node_int_>::null());
        return released;
    }
}
impl Destructible
    for std___cpp2rust_allocation_std___cpp2rust_list_node_int___std_pmr_polymorphic_allocator_int__
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.object.clone())).is_null()) {
            ({
                allocator_traits_deallocate_14(
                    LvalueRef::bind(field_ptr!(this, allocator)),
                    this.with(|__s| __s.object.clone()),
                    1_usize,
                )
            });
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, CopyAssignable, MoveAssignable)]
#[byte_size(16)]
pub struct std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub allocator:
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___,
    #[offset(8)]
    #[byte_size(8)]
    pub object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
}
impl std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__ >>, ) { let other = other.const_cast(); std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___::constructor_4_1(field_ptr!(this, allocator), LvalueRef::bind((other ).clone() )) ;
field!(this, object).write(( { allocator_traits_allocate_15 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , 1_usize , ) } ) ); } pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.as_pointer(); let mut released : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > = this .with(|__s| __s . object .clone()) ;
;
;
field!(this , object) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() ) ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . object .clone()) ).is_null() ) { ( { allocator_traits_deallocate_16 ( LvalueRef ::bind ( field_ptr!(this , allocator) ) , this .with(|__s| __s . object .clone()) , 1_usize , ) } ) ;
} } }pub fn __cpp2rust_new_node_17 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, args : Ptr< i8 > , ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >{
    let allocator = allocator.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()) . object .clone() } ).to_any() ).reinterpret_cast::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >();
                std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_2_1(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), (args ).clone() ) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_18 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()) . object .clone() } ).to_any() ).reinterpret_cast::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >();
                std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_2_2(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), LvalueRef::bind((args ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_19 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()) . object .clone() } ).to_any() ).reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >();
                std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3_1(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), RvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_20 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<i32 >, args_3 : Ptr< i8 > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()) . object .clone() } ).to_any() ).reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >();
                std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3_2(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), RvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() ), (args_3 ).clone() ) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_21 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<i32 >, args_3 : Ptr< i8 > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()) . object .clone() } ).to_any() ).reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >();
                std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3_3(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), RvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() ), (args_3 ).clone() ) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_22 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args: RvalueRef<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()) . object .clone() } ).to_any() ).reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >();
                std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3_4(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), RvalueRef::bind((args ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_23 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()) . object .clone() } ).to_any() ).reinterpret_cast::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >();
                std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::constructor_3_1(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), RvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_24(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_int___std_pmr_polymorphic_allocator_int__::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()).object.clone() }).to_any())
                    .reinterpret_cast::<std___cpp2rust_tree_node_int_>();
                std___cpp2rust_tree_node_int_::constructor_3_1(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), LvalueRef::bind((args ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_int___std_pmr_polymorphic_allocator_int__::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_25(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_forward_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_forward_node_int___std_pmr_polymorphic_allocator_int__::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()).object.clone() }).to_any())
                    .reinterpret_cast::<std___cpp2rust_forward_node_int_>();
                std___cpp2rust_forward_node_int_::constructor_2_1(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), LvalueRef::bind((args ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_forward_node_int___std_pmr_polymorphic_allocator_int__::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_26(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_list_node_int___std_pmr_polymorphic_allocator_int__::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()).object.clone() }).to_any())
                    .reinterpret_cast::<std___cpp2rust_list_node_int_>();
                std___cpp2rust_list_node_int_::constructor_2_1(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), LvalueRef::bind((args ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_list_node_int___std_pmr_polymorphic_allocator_int__::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_27(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_list_node_int___std_pmr_polymorphic_allocator_int__::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()).object.clone() }).to_any())
                    .reinterpret_cast::<std___cpp2rust_list_node_int_>();
                std___cpp2rust_list_node_int_::constructor_2_2(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), RvalueRef::bind((args ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_list_node_int___std_pmr_polymorphic_allocator_int__::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_28(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()).object.clone() }).to_any())
                    .reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__int__>();
                std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_3_1(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__int___::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), RvalueRef::bind((args_1 ).clone() ), LvalueRef::bind((args_2 ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_29 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args: LvalueRef<Const<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()) . object .clone() } ).to_any() ).reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >();
                std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3_5(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), LvalueRef::bind((args ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_30(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()).object.clone() }).to_any())
                    .reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__int__>();
                std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_3_2(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__int___::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), LvalueRef::bind((args ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_31(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()).object.clone() }).to_any())
                    .reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__int__>();
                std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_3_3(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__int___::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), RvalueRef::bind((args ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_32(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_int___std_pmr_polymorphic_allocator_int__::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()).object.clone() }).to_any())
                    .reinterpret_cast::<std___cpp2rust_tree_node_int_>();
                std___cpp2rust_tree_node_int_::constructor_3_2(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), RvalueRef::bind((args ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_tree_node_int___std_pmr_polymorphic_allocator_int__::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_33 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args: LvalueRef<(Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()) . object .clone() } ).to_any() ).reinterpret_cast::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >();
                std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::constructor_3_2(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), LvalueRef::bind((args ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_34 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args: RvalueRef<(Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::constructor_1(LvalueRef::bind((allocator ).clone() )));
        {
            {
                let __p = (({ (*allocation.borrow()) . object .clone() } ).to_any() ).reinterpret_cast::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >();
                std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::constructor_3_3(__p.clone(), allocator_arg_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ), RvalueRef::bind((args ).clone() )) ;
                __p
            };
        }
        return ({
            std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::release ( LvalueRef::bind(allocation .as_pointer() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_35(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        object!(
            allocation,
            std___cpp2rust_allocation_int__std_pmr_polymorphic_allocator_int__::constructor_1(
                LvalueRef::bind((allocator).clone())
            )
        );
        {
            let __p =
                (({ (*allocation.borrow()).object.clone() }).to_any()).reinterpret_cast::<i32>();
            (__p.clone()).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__const_int_ref ( LvalueRef ::bind ( (( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ) ;
            __p
        };
        return ({
            std___cpp2rust_allocation_int__std_pmr_polymorphic_allocator_int__::release(
                LvalueRef::bind(allocation.as_pointer()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_36(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    args: RvalueRef<i32>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        object!(
            allocation,
            std___cpp2rust_allocation_int__std_pmr_polymorphic_allocator_int__::constructor_1(
                LvalueRef::bind((allocator).clone())
            )
        );
        {
            let __p =
                (({ (*allocation.borrow()).object.clone() }).to_any()).reinterpret_cast::<i32>();
            (__p.clone()).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__int ( LvalueRef ::bind ( (( { std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__::get ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ).const_cast() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ) ;
            __p
        };
        return ({
            std___cpp2rust_allocation_int__std_pmr_polymorphic_allocator_int__::release(
                LvalueRef::bind(allocation.as_pointer()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_37(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
    mut object : Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(rebound, std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_4_1(LvalueRef::bind((allocator ).clone() )));
            ({
                allocator_traits_destroy_38(LvalueRef::bind(rebound.as_pointer()), (object).clone())
            });
            ({
                allocator_traits_deallocate_2(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_delete_39(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(rebound, std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_4_1(LvalueRef::bind((allocator ).clone() )));
            ({
                allocator_traits_destroy_40(LvalueRef::bind(rebound.as_pointer()), (object).clone())
            });
            ({
                allocator_traits_deallocate_4(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_delete_41(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
    mut object : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(rebound, std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::constructor_4_1(LvalueRef::bind((allocator ).clone() )));
            ({
                allocator_traits_destroy_42(LvalueRef::bind(rebound.as_pointer()), (object).clone())
            });
            ({
                allocator_traits_deallocate_6(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_delete_43(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    mut object: Ptr<i32>,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            let rebound: Value<std_pmr_polymorphic_allocator_int_> =
                Rc::new(RefCell::new(allocator.read()));
            ({
                allocator_traits_destroy_44(LvalueRef::bind(rebound.as_pointer()), (object).clone())
            });
            ({
                allocator_traits_deallocate_8(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_delete_45(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    mut object: Ptr<std___cpp2rust_tree_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(
                rebound,
                std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__::constructor_4_1(
                    LvalueRef::bind((allocator).clone())
                )
            );
            ({
                allocator_traits_destroy_46(LvalueRef::bind(rebound.as_pointer()), (object).clone())
            });
            ({
                allocator_traits_deallocate_10(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_delete_47(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    mut object: Ptr<std___cpp2rust_forward_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(
                rebound,
                std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__::constructor_4_1(
                    LvalueRef::bind((allocator).clone())
                )
            );
            ({
                allocator_traits_destroy_48(LvalueRef::bind(rebound.as_pointer()), (object).clone())
            });
            ({
                allocator_traits_deallocate_12(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_delete_49(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(
                rebound,
                std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__::constructor_4_1(
                    LvalueRef::bind((allocator).clone())
                )
            );
            ({
                allocator_traits_destroy_50(LvalueRef::bind(rebound.as_pointer()), (object).clone())
            });
            ({
                allocator_traits_deallocate_14(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_delete_51(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        if !((object).is_null()) {
            object!(rebound, std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___::constructor_4_1(LvalueRef::bind((allocator ).clone() )));
            ({
                allocator_traits_destroy_52(LvalueRef::bind(rebound.as_pointer()), (object).clone())
            });
            ({
                allocator_traits_deallocate_16(
                    LvalueRef::bind(rebound.as_pointer()),
                    (object).clone(),
                    1_usize,
                )
            });
        }
    }
}
pub fn __cpp2rust_copied_53(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> std_pmr_polymorphic_allocator_char_ {
    let allocator = allocator.const_cast();
    {
        return {
            let __v: Value<std_pmr_polymorphic_allocator_char_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <std_pmr_polymorphic_allocator_char_  as AllocatorTraits>::select_on_container_copy_construction((__v.as_pointer()), ((allocator ).clone()).bind_lvalue_const()) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_copied_54 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) -> std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____{
    let allocator = allocator.const_cast();
    {
        return {
            let __v: Value<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  as AllocatorTraits>::select_on_container_copy_construction((__v.as_pointer()), ((allocator ).clone()).bind_lvalue_const()) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_55(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
) -> std_pmr_polymorphic_allocator_std_pair_const_int__int__ {
    let allocator = allocator.const_cast();
    {
        return {
            let __v: Value<std_pmr_polymorphic_allocator_std_pair_const_int__int__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <std_pmr_polymorphic_allocator_std_pair_const_int__int__  as AllocatorTraits>::select_on_container_copy_construction((__v.as_pointer()), ((allocator ).clone()).bind_lvalue_const()) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_56(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
) -> std_pmr_polymorphic_allocator_int_ {
    let allocator = allocator.const_cast();
    {
        return {
            let __v: Value<std_pmr_polymorphic_allocator_int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <std_pmr_polymorphic_allocator_int_  as AllocatorTraits>::select_on_container_copy_construction((__v.as_pointer()), ((allocator ).clone()).bind_lvalue_const()) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_copied_57 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, ) -> std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__{
    let allocator = allocator.const_cast();
    {
        return {
            let __v: Value<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  as AllocatorTraits>::select_on_container_copy_construction((__v.as_pointer()), ((allocator ).clone()).bind_lvalue_const()) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_58(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ operator_eq_59(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_60(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ operator_eq_61(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_62(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ operator_eq_63(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_64(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ operator_eq_65(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_66(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ operator_eq_67(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_68(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({
            __cpp2rust_same_allocator_60(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_69(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({
            __cpp2rust_same_allocator_58(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_70(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({
            __cpp2rust_same_allocator_62(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_71(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({
            __cpp2rust_same_allocator_64(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_72(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({
            __cpp2rust_same_allocator_66(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_73(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_int_>,
    other: LvalueRef<std_pmr_polymorphic_allocator_int_>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_74(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    other: LvalueRef<std_pmr_polymorphic_allocator_char_>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_75(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
    other: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_76(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_int__int__>,
    other: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_int__int__>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_77(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >,
    other: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_78(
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
pub fn __cpp2rust_copy_allocator_79(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    other: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_80(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
    other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_81(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_int__int__>,
    other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_82(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_int_>,
    other: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_83(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >,
    other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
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
        return ({ operator_eq_84(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_int_ {}
impl std_less_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } < { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_int_ {}
impl std___cpp2rust_key_of_set_int_ {
    pub fn key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{}
impl std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub fn key ( value: LvalueRef<Const<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) >>, ) -> LvalueRef<Const<i32 >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int_
{}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int_ { pub fn key ( value: LvalueRef<Const<(Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) >>, ) -> LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__int_ {}
impl std___cpp2rust_key_of_map_int__int_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>::null() ) ;
field!(other, __allocator_) .write( Ptr::<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_39 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} this .with(|__s| __s . __allocator_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>::null() , __allocator_ : Ptr::<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_41 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} this .with(|__s| __s . __allocator_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>::null() , __allocator_ : Ptr::<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_int_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<std_pmr_polymorphic_allocator_int_>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_int_>::null() ) ;
field!(other, __allocator_) .write( Ptr::<std_pmr_polymorphic_allocator_int_>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_int_ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< std_pmr_polymorphic_allocator_int_ > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_45 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} this .with(|__s| __s . __allocator_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ { __node_ : Ptr::<std___cpp2rust_tree_node_int_>::null() , __allocator_ : Ptr::<std_pmr_polymorphic_allocator_int_>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<std_pmr_polymorphic_allocator_std_pair_const_int__int__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<std_pmr_polymorphic_allocator_std_pair_const_int__int__>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< std_pmr_polymorphic_allocator_std_pair_const_int__int__ > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_51 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} this .with(|__s| __s . __allocator_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<std_pmr_polymorphic_allocator_std_pair_const_int__int__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_int__true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int___ { position : <std___cpp2rust_tree_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__false_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__false_ {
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
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_int__std_pmr_polymorphic_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(8)]
    allocator_: std_pmr_polymorphic_allocator_int_,
}
impl std_deque_int__std_pmr_polymorphic_allocator_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(allocator.read());
        ({
            std_deque_int__std_pmr_polymorphic_allocator_int__::__append_70_const_int_ptr(
                LvalueRef::bind(this.clone()),
                ({ (*values.upgrade().deref()).begin() }),
                ({ (*values.upgrade().deref()).end() }),
            )
        });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (elem!(
                this.with(|__s| __s.slots_.clone()),
                (((this.with(|__s| __s.first_)).wrapping_add(i))
                    & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
            )
            .read()),
        );
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        ({
            std_deque_int__std_pmr_polymorphic_allocator_int__::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_int__std_pmr_polymorphic_allocator_int__::__new_63_const_int_ref(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((value).clone()),
                    )
                }),
            )
        });
    }
    pub fn push_front_49(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std_deque_int__std_pmr_polymorphic_allocator_int__::__link_front(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_int__std_pmr_polymorphic_allocator_int__::__new_63_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                }),
            )
        });
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_deque_int__std_pmr_polymorphic_allocator_int__::__delete(
                LvalueRef::bind(this.clone()),
                (elem!(
                    this.with(|__s| __s.slots_.clone()),
                    (this.with(|__s| __s.first_)
                        & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                )
                .read()),
            )
        });
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        'loop_: while (this.with(|__s| __s.size_) > 0_usize) {
            ({
                std_deque_int__std_pmr_polymorphic_allocator_int__::pop_front(LvalueRef::bind(
                    this.clone(),
                ))
            });
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_43(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        });
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (this.with(|__s| __s.size_) < this.with(|__s| __s.capacity_)) {
            return;
        }
        let mut capacity: usize = if (this.with(|__s| __s.capacity_) == 0_usize) {
            8_usize
        } else {
            (this.with(|__s| __s.capacity_)).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<i32>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<i32>::null())
                .collect::<Box<[Ptr<i32>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    elem!(slots, i).write(
                        (elem!(
                            this.with(|__s| __s.slots_.clone()),
                            (((this.with(|__s| __s.first_)).wrapping_add(i))
                                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                        )
                        .read()),
                    );
                }
                i.prefix_inc();
            }
        }
        this.with(|__s| __s.slots_.clone()).delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        ({
            std_deque_int__std_pmr_polymorphic_allocator_int__::__reserve_one(LvalueRef::bind(
                this.clone(),
            ))
        });
        elem!(
            this.with(|__s| __s.slots_.clone()),
            (((this.with(|__s| __s.first_)).wrapping_add(this.with(|__s| __s.size_)))
                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    fn __link_front(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        ({
            std_deque_int__std_pmr_polymorphic_allocator_int__::__reserve_one(LvalueRef::bind(
                this.clone(),
            ))
        });
        field!(this, first_).with_mut(|__v| {
            __v.prefix_dec();
        });
        elem!(
            this.with(|__s| __s.slots_.clone()),
            (this.with(|__s| __s.first_)
                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    fn __new_63_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) -> Ptr<i32> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_element_35(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    fn __new_63_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> Ptr<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_element_36(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    fn __append_70_const_int_ptr(this: LvalueRef<Self>, mut first: Ptr<i32>, mut last: Ptr<i32>) {
        let this = this.as_pointer();
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            ({
                std_deque_int__std_pmr_polymorphic_allocator_int__::push_back_45(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((first).clone()),
                )
            });
            first.prefix_inc();
        }
    }
}
impl Destructible for std_deque_int__std_pmr_polymorphic_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_deque_int__std_pmr_polymorphic_allocator_int__::clear(LvalueRef::bind(this.clone()))
        });
        this.with(|__s| __s.slots_.clone()).delete();
    }
}
impl std_pmr_polymorphic_allocator_char_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
    ) {
        let other = other.const_cast();
        field!(this, resource_).write(( { std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::resource ( LvalueRef::bind((other ).clone()) , ) } ) );
    }
}
impl std_pmr_polymorphic_allocator_char_ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
    ) {
        let other = other.const_cast();
        field!(this, resource_).write(( { std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::resource ( LvalueRef::bind((other ).clone()) , ) } ) );
    }
}
impl std_pmr_polymorphic_allocator_char_ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
    ) {
        let other = other.const_cast();
        field!(this, resource_).write(( { std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::resource ( LvalueRef::bind((other ).clone()) , ) } ) );
    }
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
    pub fn constructor_2(this: Ptr<Self>, mut resource: Ptr<std_pmr_memory_resource>) {
        field!(this, resource_).write((resource).clone());
    }
    pub fn allocate(this: LvalueRef<Self>, mut count: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        if (count
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div((::std::mem::size_of::<i8>() as u64)) as usize))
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
                LvalueRef::bind(this.with(|__s| __s.resource_.clone())),
                ((count as u64).wrapping_mul((::std::mem::size_of::<i8>() as u64)) as usize),
                ::std::mem::align_of::<i8>(),
            )
        })
        .reinterpret_cast::<i8>();
    }
    pub fn deallocate(this: LvalueRef<Self>, mut memory: Ptr<i8>, mut count: usize) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_pmr_memory_resource::deallocate(
                LvalueRef::bind(this.with(|__s| __s.resource_.clone())),
                (memory).to_any(),
                ((count as u64).wrapping_mul((::std::mem::size_of::<i8>() as u64)) as usize),
                ::std::mem::align_of::<i8>(),
            )
        });
    }
    pub fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
    ) -> std_pmr_polymorphic_allocator_char_ {
        let this = this.const_cast();
        return <std_pmr_polymorphic_allocator_char_>::default();
    }
    pub fn resource(this: LvalueRef<Const<Self>>) -> Ptr<std_pmr_memory_resource> {
        let this = this.const_cast();
        return this.with(|__s| __s.resource_.clone());
    }
    pub fn construct_14_char(this: LvalueRef<Self>, mut object: Ptr<i8>) {
        let this = this.as_pointer();
        {
            let __p = ((object).to_any()).reinterpret_cast::<i8>();
            (__p.clone()).write(( { std___cpp2rust_using_allocator_char_::make_1_class_std_pmr_polymorphic_allocator_char_ ( LvalueRef ::bind ( (this ).clone() ) , ) } ) ) ;
            __p
        };
    }
    pub fn destroy_15_char(this: LvalueRef<Self>, mut object: Ptr<i8>) {
        let this = this.as_pointer();
    }
}
impl Default for std_pmr_polymorphic_allocator_char_ {
    fn default() -> Self {
        {
            std_pmr_polymorphic_allocator_char_ {
                resource_: ({ get_default_resource_85() }),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_pmr_polymorphic_allocator_int_ {
    #[offset(0)]
    #[byte_size(8)]
    resource_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_polymorphic_allocator_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut resource: Ptr<std_pmr_memory_resource>) {
        field!(this, resource_).write((resource).clone());
    }
    pub fn allocate(this: LvalueRef<Self>, mut count: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        if (count
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div((::std::mem::size_of::<i32>() as u64)) as usize))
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
                LvalueRef::bind(this.with(|__s| __s.resource_.clone())),
                ((count as u64).wrapping_mul((::std::mem::size_of::<i32>() as u64)) as usize),
                ::std::mem::align_of::<i32>(),
            )
        })
        .reinterpret_cast::<i32>();
    }
    pub fn deallocate(this: LvalueRef<Self>, mut memory: Ptr<i32>, mut count: usize) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_pmr_memory_resource::deallocate(
                LvalueRef::bind(this.with(|__s| __s.resource_.clone())),
                (memory).to_any(),
                ((count as u64).wrapping_mul((::std::mem::size_of::<i32>() as u64)) as usize),
                ::std::mem::align_of::<i32>(),
            )
        });
    }
    pub fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
    ) -> std_pmr_polymorphic_allocator_int_ {
        let this = this.const_cast();
        return <std_pmr_polymorphic_allocator_int_>::default();
    }
    pub fn resource(this: LvalueRef<Const<Self>>) -> Ptr<std_pmr_memory_resource> {
        let this = this.const_cast();
        return this.with(|__s| __s.resource_.clone());
    }
    pub fn construct_14_int_const_int_ref(
        this: LvalueRef<Self>,
        mut object: Ptr<i32>,
        args: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            let __p = ((object).to_any()).reinterpret_cast::<i32>();
            (__p.clone()).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__const_int_ref ( LvalueRef ::bind ( (this ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ) ;
            __p
        };
    }
    pub fn construct_14_int_int(this: LvalueRef<Self>, mut object: Ptr<i32>, args: RvalueRef<i32>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            let __p = ((object).to_any()).reinterpret_cast::<i32>();
            (__p.clone()).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__int ( LvalueRef ::bind ( (this ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ) ;
            __p
        };
    }
    pub fn destroy_15_int(this: LvalueRef<Self>, mut object: Ptr<i32>) {
        let this = this.as_pointer();
    }
}
impl Default for std_pmr_polymorphic_allocator_int_ {
    fn default() -> Self {
        {
            std_pmr_polymorphic_allocator_int_ {
                resource_: ({ get_default_resource_85() }),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    #[offset(0)]
    #[byte_size(8)]
    resource_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut resource: Ptr< std_pmr_memory_resource > , ) { field!(this, resource_).write((resource ).clone() ); } pub fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > { let this = this.as_pointer(); if ( count > ( ( ( ( ( ( - 1_i32 as usize ) as usize ) ) . wrapping_div ( 2_usize ) as u64 ) ) . wrapping_div ( ( 40usize as u64 ) ) as usize ) ) { ::libcc2rs::throw({ let __p = Ptr::alloc(<std_bad_array_new_length  as ZeroInitialization>::zero_init()); std_bad_array_new_length::constructor_1(__p.clone()) ;
__p } , "bad_array_new_length", [("St20bad_array_new_length", |__p| Box::new(__p)), ("St9bad_alloc", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))), ("St9exception", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))), ]) ;
} return ( { std_pmr_memory_resource::allocate ( LvalueRef::bind(this .with(|__s| __s . resource_ .clone()) ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( 40usize as u64 ) ) as usize ) , 8usize , ) } ) .reinterpret_cast::<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>() ;
} pub fn deallocate ( this: LvalueRef<Self> , mut memory : Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , mut count : usize , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std_pmr_memory_resource::deallocate ( LvalueRef::bind(this .with(|__s| __s . resource_ .clone()) ) , (memory ).to_any() , ( ( ( count as u64 ) ) . wrapping_mul ( ( 40usize as u64 ) ) as usize ) , 8usize , ) } ) ;
} pub fn select_on_container_copy_construction ( this: LvalueRef<Const<Self>> , ) -> std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { let this = this.const_cast(); return <std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >::default() ;
} pub fn resource ( this: LvalueRef<Const<Self>> , ) -> Ptr< std_pmr_memory_resource > { let this = this.const_cast(); return this .with(|__s| __s . resource_ .clone()) ;
} pub fn construct_14_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____const_char__ref_arr35arr ( this: LvalueRef<Self> , mut object : Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , args : Ptr< i8 > , ) { let this = this.as_pointer(); { let __p = ((object ).to_any() ).reinterpret_cast::<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >(); ( { std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______const_char__ref_arr35arr ( __p.clone() , LvalueRef ::bind ( (this ).clone() ) , (args ).clone() , ) } ) ;
__p } ;
} pub fn construct_14_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( this: LvalueRef<Self> , mut object : Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , args: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let this = this.as_pointer(); let args = args.as_pointer(); { let __p = ((object ).to_any() ).reinterpret_cast::<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >(); ( { std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __p.clone() , LvalueRef ::bind ( (this ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
__p } ;
} pub fn destroy_15_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( this: LvalueRef<Self> , mut object : Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , ) { let this = this.as_pointer(); ( { <std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ as Destructible>::destroy ( LvalueRef::bind((object ).clone()) , ) } ) ;
} }
impl Default for std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { fn default() -> Self { { std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { resource_ : ( { get_default_resource_85 ( ) } ) , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    resource_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut resource: Ptr< std_pmr_memory_resource > , ) { field!(this, resource_).write((resource ).clone() ); } pub fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > { let this = this.as_pointer(); if ( count > ( ( ( ( ( ( - 1_i32 as usize ) as usize ) ) . wrapping_div ( 2_usize ) as u64 ) ) . wrapping_div ( ( 48usize as u64 ) ) as usize ) ) { ::libcc2rs::throw({ let __p = Ptr::alloc(<std_bad_array_new_length  as ZeroInitialization>::zero_init()); std_bad_array_new_length::constructor_1(__p.clone()) ;
__p } , "bad_array_new_length", [("St20bad_array_new_length", |__p| Box::new(__p)), ("St9bad_alloc", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))), ("St9exception", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))), ]) ;
} return ( { std_pmr_memory_resource::allocate ( LvalueRef::bind(this .with(|__s| __s . resource_ .clone()) ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( 48usize as u64 ) ) as usize ) , 8usize , ) } ) .reinterpret_cast::<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>)>() ;
} pub fn deallocate ( this: LvalueRef<Self> , mut memory : Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > , mut count : usize , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std_pmr_memory_resource::deallocate ( LvalueRef::bind(this .with(|__s| __s . resource_ .clone()) ) , (memory ).to_any() , ( ( ( count as u64 ) ) . wrapping_mul ( ( 48usize as u64 ) ) as usize ) , 8usize , ) } ) ;
} pub fn select_on_container_copy_construction ( this: LvalueRef<Const<Self>> , ) -> std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { let this = this.const_cast(); return <std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >::default() ;
} pub fn resource ( this: LvalueRef<Const<Self>> , ) -> Ptr< std_pmr_memory_resource > { let this = this.const_cast(); return this .with(|__s| __s . resource_ .clone()) ;
} }
impl Default for std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn default() -> Self { { std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { resource_ : ( { get_default_resource_85 ( ) } ) , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__
{
    #[offset(0)]
    #[byte_size(8)]
    resource_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut resource: Ptr< std_pmr_memory_resource > , ) { field!(this, resource_).write((resource ).clone() ); } pub fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> Ptr< (Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) > { let this = this.as_pointer(); if ( count > ( ( ( ( ( ( - 1_i32 as usize ) as usize ) ) . wrapping_div ( 2_usize ) as u64 ) ) . wrapping_div ( ( 48usize as u64 ) ) as usize ) ) { ::libcc2rs::throw({ let __p = Ptr::alloc(<std_bad_array_new_length  as ZeroInitialization>::zero_init()); std_bad_array_new_length::constructor_1(__p.clone()) ;
__p } , "bad_array_new_length", [("St20bad_array_new_length", |__p| Box::new(__p)), ("St9bad_alloc", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))), ("St9exception", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))), ]) ;
} return ( { std_pmr_memory_resource::allocate ( LvalueRef::bind(this .with(|__s| __s . resource_ .clone()) ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( 48usize as u64 ) ) as usize ) , 8usize , ) } ) .reinterpret_cast::<(Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>)>() ;
} pub fn deallocate ( this: LvalueRef<Self> , mut memory : Ptr< (Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) > , mut count : usize , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std_pmr_memory_resource::deallocate ( LvalueRef::bind(this .with(|__s| __s . resource_ .clone()) ) , (memory ).to_any() , ( ( ( count as u64 ) ) . wrapping_mul ( ( 48usize as u64 ) ) as usize ) , 8usize , ) } ) ;
} pub fn select_on_container_copy_construction ( this: LvalueRef<Const<Self>> , ) -> std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { let this = this.const_cast(); return <std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >::default() ;
} pub fn resource ( this: LvalueRef<Const<Self>> , ) -> Ptr< std_pmr_memory_resource > { let this = this.const_cast(); return this .with(|__s| __s . resource_ .clone()) ;
} }
impl Default for std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { fn default() -> Self { { std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { resource_ : ( { get_default_resource_85 ( ) } ) , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_pmr_polymorphic_allocator_std_pair_const_int__int__ {
    #[offset(0)]
    #[byte_size(8)]
    resource_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_polymorphic_allocator_std_pair_const_int__int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut resource: Ptr<std_pmr_memory_resource>) {
        field!(this, resource_).write((resource).clone());
    }
    pub fn allocate(this: LvalueRef<Self>, mut count: usize) -> Ptr<(Value<i32>, Value<i32>)> {
        let this = this.as_pointer();
        if (count
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div((8usize as u64)) as usize))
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
                LvalueRef::bind(this.with(|__s| __s.resource_.clone())),
                ((count as u64).wrapping_mul((8usize as u64)) as usize),
                4usize,
            )
        })
        .reinterpret_cast::<(Value<i32>, Value<i32>)>();
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut memory: Ptr<(Value<i32>, Value<i32>)>,
        mut count: usize,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_pmr_memory_resource::deallocate(
                LvalueRef::bind(this.with(|__s| __s.resource_.clone())),
                (memory).to_any(),
                ((count as u64).wrapping_mul((8usize as u64)) as usize),
                4usize,
            )
        });
    }
    pub fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
    ) -> std_pmr_polymorphic_allocator_std_pair_const_int__int__ {
        let this = this.const_cast();
        return <std_pmr_polymorphic_allocator_std_pair_const_int__int__>::default();
    }
    pub fn resource(this: LvalueRef<Const<Self>>) -> Ptr<std_pmr_memory_resource> {
        let this = this.const_cast();
        return this.with(|__s| __s.resource_.clone());
    }
}
impl Default for std_pmr_polymorphic_allocator_std_pair_const_int__int__ {
    fn default() -> Self {
        {
            std_pmr_polymorphic_allocator_std_pair_const_int__int__ {
                resource_: ({ get_default_resource_85() }),
            }
        }
    }
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_4_1(this: Ptr<Self>, other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let other = other.const_cast(); field!(this, resource_).write(( { std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::resource ( LvalueRef::bind((other ).clone()) , ) } ) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    resource_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > { let this = this.as_pointer(); if ( count > ( ( ( ( ( ( - 1_i32 as usize ) as usize ) ) . wrapping_div ( 2_usize ) as u64 ) ) . wrapping_div ( ( 56usize as u64 ) ) as usize ) ) { ::libcc2rs::throw({ let __p = Ptr::alloc(<std_bad_array_new_length  as ZeroInitialization>::zero_init()); std_bad_array_new_length::constructor_1(__p.clone()) ;
__p } , "bad_array_new_length", [("St20bad_array_new_length", |__p| Box::new(__p)), ("St9bad_alloc", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))), ("St9exception", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))), ]) ;
} return ( { std_pmr_memory_resource::allocate ( LvalueRef::bind(this .with(|__s| __s . resource_ .clone()) ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( 56usize as u64 ) ) as usize ) , 8usize , ) } ) .reinterpret_cast::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>() ;
} pub fn deallocate ( this: LvalueRef<Self> , mut memory : Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , mut count : usize , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std_pmr_memory_resource::deallocate ( LvalueRef::bind(this .with(|__s| __s . resource_ .clone()) ) , (memory ).to_any() , ( ( ( count as u64 ) ) . wrapping_mul ( ( 56usize as u64 ) ) as usize ) , 8usize , ) } ) ;
} pub fn destroy_15_struct_std___cpp2rust_list_node_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( this: LvalueRef<Self> , mut object : Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , ) { let this = this.as_pointer(); Destructible::destroy(ReferenceBinding::bind_lvalue((object ).clone())) ;
} }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { pub  fn constructor_4_1(this: Ptr<Self>, other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let other = other.const_cast(); field!(this, resource_).write(( { std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::resource ( LvalueRef::bind((other ).clone()) , ) } ) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____
{
    #[offset(0)]
    #[byte_size(8)]
    resource_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { pub fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > { let this = this.as_pointer(); if ( count > ( ( ( ( ( ( - 1_i32 as usize ) as usize ) ) . wrapping_div ( 2_usize ) as u64 ) ) . wrapping_div ( ( 80usize as u64 ) ) as usize ) ) { ::libcc2rs::throw({ let __p = Ptr::alloc(<std_bad_array_new_length  as ZeroInitialization>::zero_init()); std_bad_array_new_length::constructor_1(__p.clone()) ;
__p } , "bad_array_new_length", [("St20bad_array_new_length", |__p| Box::new(__p)), ("St9bad_alloc", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))), ("St9exception", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))), ]) ;
} return ( { std_pmr_memory_resource::allocate ( LvalueRef::bind(this .with(|__s| __s . resource_ .clone()) ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( 80usize as u64 ) ) as usize ) , 8usize , ) } ) .reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>() ;
} pub fn deallocate ( this: LvalueRef<Self> , mut memory : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > , mut count : usize , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std_pmr_memory_resource::deallocate ( LvalueRef::bind(this .with(|__s| __s . resource_ .clone()) ) , (memory ).to_any() , ( ( ( count as u64 ) ) . wrapping_mul ( ( 80usize as u64 ) ) as usize ) , 8usize , ) } ) ;
} pub fn destroy_15_struct_std___cpp2rust_tree_node_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_______ ( this: LvalueRef<Self> , mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > , ) { let this = this.as_pointer(); Destructible::destroy(ReferenceBinding::bind_lvalue((object ).clone())) ;
} }
impl std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { pub  fn constructor_4_1(this: Ptr<Self>, other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, ) { let other = other.const_cast(); field!(this, resource_).write(( { std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::resource ( LvalueRef::bind((other ).clone()) , ) } ) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___
{
    #[offset(0)]
    #[byte_size(8)]
    resource_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { pub fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > { let this = this.as_pointer(); if ( count > ( ( ( ( ( ( - 1_i32 as usize ) as usize ) ) . wrapping_div ( 2_usize ) as u64 ) ) . wrapping_div ( ( 64usize as u64 ) ) as usize ) ) { ::libcc2rs::throw({ let __p = Ptr::alloc(<std_bad_array_new_length  as ZeroInitialization>::zero_init()); std_bad_array_new_length::constructor_1(__p.clone()) ;
__p } , "bad_array_new_length", [("St20bad_array_new_length", |__p| Box::new(__p)), ("St9bad_alloc", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))), ("St9exception", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))), ]) ;
} return ( { std_pmr_memory_resource::allocate ( LvalueRef::bind(this .with(|__s| __s . resource_ .clone()) ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( 64usize as u64 ) ) as usize ) , 8usize , ) } ) .reinterpret_cast::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>() ;
} pub fn deallocate ( this: LvalueRef<Self> , mut memory : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > , mut count : usize , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std_pmr_memory_resource::deallocate ( LvalueRef::bind(this .with(|__s| __s . resource_ .clone()) ) , (memory ).to_any() , ( ( ( count as u64 ) ) . wrapping_mul ( ( 64usize as u64 ) ) as usize ) , 8usize , ) } ) ;
} pub fn destroy_15_struct_std___cpp2rust_hash_node_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int___ ( this: LvalueRef<Self> , mut object : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > , ) { let this = this.as_pointer(); Destructible::destroy(ReferenceBinding::bind_lvalue((object ).clone())) ;
} }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let other = other.const_cast();
        field!(this, resource_).write(
            ({ std_pmr_polymorphic_allocator_int_::resource(LvalueRef::bind((other).clone())) }),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ {
    #[offset(0)]
    #[byte_size(8)]
    resource_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ {
    pub fn allocate(this: LvalueRef<Self>, mut count: usize) -> Ptr<std___cpp2rust_tree_node_int_> {
        let this = this.as_pointer();
        if (count
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div((32usize as u64)) as usize))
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
                LvalueRef::bind(this.with(|__s| __s.resource_.clone())),
                ((count as u64).wrapping_mul((32usize as u64)) as usize),
                8usize,
            )
        })
        .reinterpret_cast::<std___cpp2rust_tree_node_int_>();
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut memory: Ptr<std___cpp2rust_tree_node_int_>,
        mut count: usize,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_pmr_memory_resource::deallocate(
                LvalueRef::bind(this.with(|__s| __s.resource_.clone())),
                (memory).to_any(),
                ((count as u64).wrapping_mul((32usize as u64)) as usize),
                8usize,
            )
        });
    }
    pub fn destroy_15_struct_std___cpp2rust_tree_node_int_(
        this: LvalueRef<Self>,
        mut object: Ptr<std___cpp2rust_tree_node_int_>,
    ) {
        let this = this.as_pointer();
    }
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let other = other.const_cast();
        field!(this, resource_).write(
            ({ std_pmr_polymorphic_allocator_int_::resource(LvalueRef::bind((other).clone())) }),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__ {
    #[offset(0)]
    #[byte_size(8)]
    resource_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__ {
    pub fn allocate(
        this: LvalueRef<Self>,
        mut count: usize,
    ) -> Ptr<std___cpp2rust_forward_node_int_> {
        let this = this.as_pointer();
        if (count
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div((16usize as u64)) as usize))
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
                LvalueRef::bind(this.with(|__s| __s.resource_.clone())),
                ((count as u64).wrapping_mul((16usize as u64)) as usize),
                8usize,
            )
        })
        .reinterpret_cast::<std___cpp2rust_forward_node_int_>();
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut memory: Ptr<std___cpp2rust_forward_node_int_>,
        mut count: usize,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_pmr_memory_resource::deallocate(
                LvalueRef::bind(this.with(|__s| __s.resource_.clone())),
                (memory).to_any(),
                ((count as u64).wrapping_mul((16usize as u64)) as usize),
                8usize,
            )
        });
    }
    pub fn destroy_15_struct_std___cpp2rust_forward_node_int_(
        this: LvalueRef<Self>,
        mut object: Ptr<std___cpp2rust_forward_node_int_>,
    ) {
        let this = this.as_pointer();
    }
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let other = other.const_cast();
        field!(this, resource_).write(
            ({ std_pmr_polymorphic_allocator_int_::resource(LvalueRef::bind((other).clone())) }),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ {
    #[offset(0)]
    #[byte_size(8)]
    resource_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ {
    pub fn allocate(this: LvalueRef<Self>, mut count: usize) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        if (count
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div((24usize as u64)) as usize))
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
                LvalueRef::bind(this.with(|__s| __s.resource_.clone())),
                ((count as u64).wrapping_mul((24usize as u64)) as usize),
                8usize,
            )
        })
        .reinterpret_cast::<std___cpp2rust_list_node_int_>();
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut memory: Ptr<std___cpp2rust_list_node_int_>,
        mut count: usize,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_pmr_memory_resource::deallocate(
                LvalueRef::bind(this.with(|__s| __s.resource_.clone())),
                (memory).to_any(),
                ((count as u64).wrapping_mul((24usize as u64)) as usize),
                8usize,
            )
        });
    }
    pub fn destroy_15_struct_std___cpp2rust_list_node_int_(
        this: LvalueRef<Self>,
        mut object: Ptr<std___cpp2rust_list_node_int_>,
    ) {
        let this = this.as_pointer();
    }
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    ) {
        let other = other.const_cast();
        field!(this, resource_).write(
            ({
                std_pmr_polymorphic_allocator_std_pair_const_int__int__::resource(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ {
    #[offset(0)]
    #[byte_size(8)]
    resource_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ {
    pub fn allocate(
        this: LvalueRef<Self>,
        mut count: usize,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
        let this = this.as_pointer();
        if (count
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div((40usize as u64)) as usize))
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
                LvalueRef::bind(this.with(|__s| __s.resource_.clone())),
                ((count as u64).wrapping_mul((40usize as u64)) as usize),
                8usize,
            )
        })
        .reinterpret_cast::<std___cpp2rust_tree_node_std_pair_const_int__int__>();
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut memory: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
        mut count: usize,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_pmr_memory_resource::deallocate(
                LvalueRef::bind(this.with(|__s| __s.resource_.clone())),
                (memory).to_any(),
                ((count as u64).wrapping_mul((40usize as u64)) as usize),
                8usize,
            )
        });
    }
    pub fn destroy_15_struct_std___cpp2rust_tree_node_struct_std_pair_const_int__int___(
        this: LvalueRef<Self>,
        mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    ) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_forward_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_forward_link>,
}
impl std___cpp2rust_forward_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_forward_link {
    fn default() -> Self {
        {
            std___cpp2rust_forward_link {
                next: Ptr::<std___cpp2rust_forward_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_forward_node_int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_forward_link>::default());
        field!(this, value).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__const_int_ref ( LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_forward_node_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_forward_link,
    #[offset(8)]
    pub value: i32,
}
impl Upcast<std___cpp2rust_forward_link> for std___cpp2rust_forward_node_int_ {
    fn upcast(__p: Ptr<std___cpp2rust_forward_node_int_>) -> Ptr<std___cpp2rust_forward_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_forward_node_int_> for std___cpp2rust_forward_link {
    fn downcast(__p: Ptr<std___cpp2rust_forward_link>) -> Ptr<std___cpp2rust_forward_node_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_forward_node_int_>(offset_of_field!(
                std___cpp2rust_forward_node_int_,
                __base
            ))
        })
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_forward_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_forward_link>,
}
impl std___cpp2rust_forward_iterator_int__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_forward_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_forward_node_int_>(offset_of_field!(
                    std___cpp2rust_forward_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_forward_iterator_int__false_> {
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
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_forward_iterator_int__false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_forward_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = ForwardIteratorTag;
}
impl std___cpp2rust_forward_iterator_int__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_forward_iterator_int__false_>>,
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
pub struct std___cpp2rust_forward_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_forward_link>,
}
impl std___cpp2rust_forward_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_forward_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_forward_list_int__std_pmr_polymorphic_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_forward_link>,
    #[offset(8)]
    #[byte_size(8)]
    allocator_: std_pmr_polymorphic_allocator_int_,
}
impl std_forward_list_int__std_pmr_polymorphic_allocator_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, head_).write(Ptr::alloc(<std___cpp2rust_forward_link>::default()));
        field!(this, allocator_).write(allocator.read());
        {
            temporary!(__tmp_12: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_forward_list_int__std_pmr_polymorphic_allocator_int__::insert_after_40_const_int_ptr_0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_forward_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_forward_iterator_int__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(( { std_forward_list_int__std_pmr_polymorphic_allocator_int__::before_begin_19 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , )
            })
        };
    }
    pub fn before_begin_19(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.head_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_25(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                Ptr::<std___cpp2rust_forward_link>::null(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn front_30(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            (this
                .with(|__s| __s.head_.clone())
                .with(|__s| __s.next.clone()))
            .map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_forward_node_int_>(
                offset_of_field!(std___cpp2rust_forward_node_int_, __base)
            )),
            value
        ));
    }
    pub fn erase_after_43(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_forward_iterator_int__true_,
        mut last: std___cpp2rust_forward_iterator_int__true_,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        'loop_: while ({ first.__link_.with(|__s| __s.next.clone()) } != { (last.__link_).clone() })
        {
            ({
                std_forward_list_int__std_pmr_polymorphic_allocator_int__::__delete(
                    LvalueRef::bind(this.clone()),
                    ({
                        std_forward_list_int__std_pmr_polymorphic_allocator_int__::__unlink_after(
                            (first.__link_).clone(),
                        )
                    }),
                )
            });
        }
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (last.__link_).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            temporary!(__tmp_13: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_14: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_forward_list_int__std_pmr_polymorphic_allocator_int__::erase_after_43(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_13 = Rc::new(RefCell::new(
                                    ({
                                        std_forward_list_int__std_pmr_polymorphic_allocator_int__::before_begin_19 ( LvalueRef::bind(this.clone()) , )
                                    })
                                ))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_14 = Rc::new(RefCell::new(
                                    ({
                                        std_forward_list_int__std_pmr_polymorphic_allocator_int__::end_25 ( LvalueRef::bind(this.clone()) , )
                                    })
                                ))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            })
        };
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_forward_node_int_>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_47(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        });
    }
    fn __link(
        mut before: Ptr<std___cpp2rust_forward_link>,
        mut link: Ptr<std___cpp2rust_forward_link>,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        field!(link, next).write(before.with(|__s| __s.next.clone()));
        field!(before, next).write((link).clone());
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __unlink_after(
        mut before: Ptr<std___cpp2rust_forward_link>,
    ) -> Ptr<std___cpp2rust_forward_node_int_> {
        let mut link: Ptr<std___cpp2rust_forward_link> = before.with(|__s| __s.next.clone());
        field!(before, next).write(link.with(|__s| __s.next.clone()));
        return (link).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_forward_node_int_>(offset_of_field!(
                std___cpp2rust_forward_node_int_,
                __base
            ))
        });
    }
    pub fn insert_after_40_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        object!(
            inserted,
            std___cpp2rust_forward_iterator_int__false_::constructor_2((position.__link_).clone())
        );
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            MoveAssignable::move_assign((inserted .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(( { std_forward_list_int__std_pmr_polymorphic_allocator_int__::__link ( { (*inserted.borrow()) . __link_ .clone() } , (( { std_forward_list_int__std_pmr_polymorphic_allocator_int__::__new_65_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ))).as_pointer()).bind_rvalue()).as_pointer() ;
            first.prefix_inc();
        }
        return (*inserted.borrow()).clone();
    }
    fn __new_65_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> Ptr<std___cpp2rust_forward_node_int_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_node_25(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
}
impl Destructible for std_forward_list_int__std_pmr_polymorphic_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_forward_list_int__std_pmr_polymorphic_allocator_int__::clear(LvalueRef::bind(
                this.clone(),
            ))
        });
        this.with(|__s| __s.head_.clone()).delete();
    }
}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct __pthread_internal_list {
    #[offset(0)]
    #[byte_size(8)]
    pub __prev: Ptr<__pthread_internal_list>,
    #[offset(8)]
    #[byte_size(8)]
    pub __next: Ptr<__pthread_internal_list>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct __pthread_mutex_s {
    #[offset(0)]
    pub __lock: i32,
    #[offset(4)]
    pub __count: u32,
    #[offset(8)]
    pub __owner: i32,
    #[offset(12)]
    pub __nusers: u32,
    #[offset(16)]
    pub __kind: i32,
    #[offset(20)]
    pub __spins: i16,
    #[offset(22)]
    pub __elision: i16,
    #[offset(24)]
    #[byte_size(16)]
    pub __list: __pthread_internal_list,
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
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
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
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let chars = chars.const_cast();
        let self_: Ptr<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        > = (chars).clone();
        return {
            temporary!(__tmp_15: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            StringHash::hash((&(*temporary!(__tmp_15 = Rc::new(RefCell::new({ let mut __tmp_16 = { ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind((self_ ).clone()) , ) } ) .reinterpret_cast::<i8>()  };let mut __tmp_17 = { ( ( ( ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::size ( LvalueRef::bind((self_ ).clone()) , ) } ) as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<i8>() as u64 ) ) as usize )  }; let mut __v = Vec::with_capacity((__tmp_17 ) + 1); (__tmp_16 ).with_slice((__tmp_17 ), |__s| __v.extend_from_slice(__s)); __v.push(0); __v } ))) .upgrade().deref()) ))
        };
    }
}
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
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.clone());
    }
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) && (i < other.size_) {
                'for_body: {
                    if ({
                        char_traits_lt_87(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    }) {
                        return -1_i32;
                    }
                    if ({
                        char_traits_lt_87(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                        )
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (this.with(|__s| __s.size_) < other.size_) {
            -1_i32
        } else {
            if (this.with(|__s| __s.size_) > other.size_) {
                1
            } else {
                0
            }
        };
    }
}
pub fn operator_cmp_88(
    a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let mut order: i32 = ({
        std_basic_string_view_char__std_char_traits_char__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    });
    return if (order < 0) {
        (*libcc2rs::strong_ordering_less().upgrade().deref())
    } else {
        if (order > 0) {
            (*libcc2rs::strong_ordering_greater().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equivalent().upgrade().deref())
        }
    };
}
pub fn operator_shl_89(
    out: LvalueRef<Stream>,
    chars: std_basic_string_view_char__std_char_traits_char__,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let chars: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(chars));
    return LvalueRef::bind({
        let mut __tmp_18 = {
            {
                let mut __tmp_19 = {
                    ({
                        std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                            chars.as_pointer(),
                        ))
                    })
                };
                let mut __tmp_20 = {
                    ({
                        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                            chars.as_pointer(),
                        ))
                    })
                };
                let mut __v = Vec::with_capacity((__tmp_20) + 1);
                (__tmp_19).with_slice((__tmp_20), |__s| __v.extend_from_slice(__s));
                __v.push(0);
                __v
            }
        };
        out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_18))));
        (out).clone()
    });
}
libcc2rs::shared_static!(
    pub static npos_90: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
pub fn operator_eq_84(
    a: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.size_) } == { b.with(|__s| __s.size_) })
        && (({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::compare_147 ( LvalueRef::bind((a ).clone()) , LvalueRef ::bind ( (b ).clone() ) , )
        }) == 0);
}
pub fn operator_cmp_91(
    a: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        operator_cmp_88(
            ({
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind((a ).clone()) , )
            }),
            ({
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind((b ).clone()) , )
            }),
        )
    });
}
pub fn operator_shl_92(
    os: LvalueRef<Stream>,
    s: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    let s = s.const_cast();
    return LvalueRef ::bind ( (( { operator_shl_89 ( LvalueRef ::bind ( (os ).clone() ) , ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind((s ).clone()) , ) } ) , ) } ) ).as_pointer() ) ;
}
pub type anon_93 = usize;
pub const anon_93___local: anon_93 = 15;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
            temporary!(__tmp_21: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(this.clone(), LvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(( { __cpp2rust_copied_53 ( LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ))) ))
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::append_56 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , )
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_pointer();
        field!(this, data_).write(other.with(|__s| __s.data_.clone()));
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, capacity_).write(other.with(|__s| __s.capacity_));
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(other.with(|__s| __s.allocator_.clone()));
        ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__release ( LvalueRef::bind((other ).clone()) , )
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) {
        let other = other.const_cast();
        let allocator = allocator.const_cast();
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::append_56 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , )
        });
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) {
        let other = other.as_pointer();
        let allocator = allocator.const_cast();
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
        });
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i8>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn operator_assign_19(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_75 ( LvalueRef::bind(this.clone()) , chars , ) } ) ).as_pointer() ) ;
    }
    pub fn to_std_basic_string_view_char__std_char_traits_char__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                __v.as_pointer(),
                ({
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind(this.clone()) , )
                }),
                this.with(|__s| __s.size_),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<i8>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if (this.with(|__s| __s.capacity_) > (anon_93___local as usize)) {
            this.with(|__s| __s.capacity_)
        } else {
            (anon_93___local as usize)
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__set_size ( LvalueRef::bind(this.clone()) , 0_usize , )
        });
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = this.as_pointer();
        if (n > (this.with(|__s| __s.capacity_)).wrapping_sub(this.with(|__s| __s.size_))) {
            let mut old_capacity: usize = this.with(|__s| __s.capacity_);
            let mut old: Ptr<i8> = ({
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__grow ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
            ({
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( this .with(|__s| __s . data_ .clone()) . offset ( ( this .with(|__s| __s . size_ ) ) as isize ) , (chars ).clone() , n , )
            });
            ({
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            });
        } else {
            ({
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( this .with(|__s| __s . data_ .clone()) . offset ( ( this .with(|__s| __s . size_ ) ) as isize ) , (chars ).clone() , n , )
            });
        }
        if (n != 0_usize) {
            ({
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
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
        return LvalueRef::bind(if (this == (other)) {
            (this).clone()
        } else {
            ( (( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_74 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , ) } ) ).as_pointer() )
        });
    }
    pub fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            if ({
                __cpp2rust_takes_memory_69(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
                });
                ({
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__release ( LvalueRef::bind(this.clone()) , )
                });
                ({
                    __cpp2rust_move_allocator_74(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                });
                ({
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                });
            } else {
                ({
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_74 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_114 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , )
                });
                ({
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::clear ( LvalueRef::bind((other ).clone()) , )
                });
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
        return LvalueRef ::bind ( (( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::replace_96 ( LvalueRef::bind(this.clone()) , 0_usize , this .with(|__s| __s . size_ ) , chars , n , ) } ) ).as_pointer() ) ;
    }
    pub fn assign_75(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_74 ( LvalueRef::bind(this.clone()) , (chars ).clone() , ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__length ( (chars ).clone() , ) } ) , ) } ) ).as_pointer() ) ;
    }
    pub fn erase_93(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = this.as_pointer();
        ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__check ( LvalueRef::bind(this.clone()) , pos , Ptr::<i8 >::from_string_literal(b"basic_string::erase" ) , )
        });
        n = ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__limit ( LvalueRef::bind(this.clone()) , pos , n , )
        });
        if (n != 0_usize) {
            ({
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( this .with(|__s| __s . data_ .clone()) . offset ( ( pos ) as isize ) , this .with(|__s| __s . data_ .clone()) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
            });
            ({
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( n ) , )
            });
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
        ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__check ( LvalueRef::bind(this.clone()) , pos , Ptr::<i8 >::from_string_literal(b"basic_string::replace" ) , )
        });
        n = ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__limit ( LvalueRef::bind(this.clone()) , pos , n , )
        });
        if (chars_n == 0_usize) {
            return LvalueRef ::bind ( (( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::erase_93 ( LvalueRef::bind(this.clone()) , pos , n , ) } ) ).as_pointer() ) ;
        }
        let mut size: usize = ((this.with(|__s| __s.size_)).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if (size > this.with(|__s| __s.capacity_)) {
            ({
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__next_capacity ( LvalueRef::bind(this.clone()) , size , )
            })
        } else {
            this.with(|__s| __s.capacity_)
        };
        let mut replaced: Ptr<i8> = ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        });
        ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( (replaced ).clone() , ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_114 ( LvalueRef::bind(this.clone()) , ) } ) , pos , )
        });
        ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( replaced . offset ( ( pos ) as isize ) , (chars ).clone() , chars_n , )
        });
        ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( replaced . offset ( ( pos ) as isize ) . offset ( ( chars_n ) as isize ) , ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_114 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
        });
        ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__set_size ( LvalueRef::bind(this.clone()) , size , )
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return if !(this.with(|__s| __s.data_.clone())).is_null() {
            this.with(|__s| __s.data_.clone())
        } else {
            (field_ptr!(this, empty_))
        };
    }
    pub fn data_114(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__data ( LvalueRef::bind(this.clone()) , )
        });
    }
    pub fn get_allocator(this: LvalueRef<Const<Self>>) -> std_pmr_polymorphic_allocator_char_ {
        let this = this.const_cast();
        return this.with(|__s| __s.allocator_.clone());
    }
    pub fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__compare ( ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) , this .with(|__s| __s . size_ ) , ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , )
        });
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_22: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_22 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_94(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_22.as_pointer()),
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
            'loop_: while (i < n) {
                'for_body: {
                    elem!(to, i).write((elem!(from, i).read()));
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
                    if ({
                        char_traits_lt_87(
                            LvalueRef::bind(a.offset((i) as isize)),
                            LvalueRef::bind(b.offset((i) as isize)),
                        )
                    }) {
                        return -1_i32;
                    }
                    if ({
                        char_traits_lt_87(
                            LvalueRef::bind(b.offset((i) as isize)),
                            LvalueRef::bind(a.offset((i) as isize)),
                        )
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (a_n < b_n) {
            -1_i32
        } else {
            if (a_n > b_n) { 1 } else { 0 }
        };
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return if !(this.with(|__s| __s.data_.clone())).is_null() {
            this.with(|__s| __s.data_.clone())
        } else {
            (field_ptr!(this, empty_))
        };
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if (pos > this.with(|__s| __s.size_)) {
            ({ throwing___throw_out_of_range_95((what).clone()) });
        }
    }
    fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.const_cast();
        return if (n < (this.with(|__s| __s.size_)).wrapping_sub(pos)) {
            n
        } else {
            (this.with(|__s| __s.size_)).wrapping_sub(pos)
        };
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(this.with(|__s| __s.data_.clone())).is_null() {
            elem!(this.with(|__s| __s.data_.clone()), n).write(0_i8);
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
            let mut allocated: Ptr<i8> = ({
                allocator_traits_allocate_96(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    (n).wrapping_add(1_usize),
                )
            });
            {
                let mut i: usize = 0_usize;
                'loop_: while (i <= n) {
                    'for_body: {
                        ({
                            allocator_traits_construct_97(
                                LvalueRef::bind(field_ptr!(this, allocator_)),
                                allocated.offset((i) as isize),
                            )
                        });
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
                ({
                    allocator_traits_deallocate_98(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        (allocated).clone(),
                        (n).wrapping_add(1_usize),
                    )
                });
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
        if ({
            __cpp2rust_same_allocator_58(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        }) {
            field!(this, data_).write(other.with(|__s| __s.data_.clone()));
            field!(this, size_).write(other.with(|__s| __s.size_));
            field!(this, capacity_).write(other.with(|__s| __s.capacity_));
            ({
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__release ( LvalueRef::bind((other ).clone()) , )
            });
        } else {
            ({
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::append_56 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_114 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , )
            });
            ({
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::clear ( LvalueRef::bind((other ).clone()) , )
            });
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if (n
            > ({
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::max_size ( LvalueRef::bind(this.clone()) , )
            }))
        {
            ({
                throwing___throw_length_error_99(Ptr::<i8>::from_string_literal(
                    b"basic_string::_M_create",
                ))
            });
        }
        return if ( ( n < ( 2_usize ) . wrapping_mul ( ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) ) ) && ( ( n > ( anon_93___local as usize ) ) ) { ( 2_usize ) . wrapping_mul ( ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        let mut capacity: usize = ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        });
        let mut grown: Ptr<i8> = ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        });
        ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( (grown ).clone() , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . size_ ) , )
        });
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i8> = this.with(|__s| __s.data_.clone());
        field!(this, data_).write((grown).clone());
        return old;
    }
}
impl Destructible
    for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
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
        if (this != (other)) {
            if ({
                __cpp2rust_replaces_allocator_78(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
                });
                ({
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__release ( LvalueRef::bind(this.clone()) , )
                });
            }
            ({
                __cpp2rust_copy_allocator_79(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
        }
        return LvalueRef ::bind ( (( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_72 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ).as_pointer() ) ;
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
        return LvalueRef ::bind ( (( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_73 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (other ).clone() ) , ) } ) ).as_pointer() ) ;
    }
}
pub type std_memory_order = i32;
pub const std_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_release: std_memory_order = 3;
pub const std_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_seq_cst: std_memory_order = 5;
libcc2rs::shared_static!(
    pub static memory_order_seq_cst_100: Value<std_memory_order> =
        Rc::new(RefCell::new(std_memory_order_seq_cst));
);
impl std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub  fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<Ptr< std_pmr_memory_resource > >, ) { let value = value.as_pointer(); std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::constructor_2(field_ptr!(this, __base), LvalueRef::bind((value ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_,
}
impl Upcast<std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_> for std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ {  fn upcast(__p: Ptr< std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ > ) -> Ptr< std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {  fn downcast(__p: Ptr< std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ > ) -> Ptr< std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__>(offset_of_field!(std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__, __base))) } }
impl std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn load ( this: LvalueRef<Const<Self>> , mut _a0 : std_memory_order , ) -> Ptr< std_pmr_memory_resource > { let this = this.const_cast(); return ::libcc2rs::atomic_load(( { std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::__object ( LvalueRef::bind(field_ptr!(this , __base) ) , ) } ) ) ;
} pub fn exchange ( this: LvalueRef<Self> , mut value : Ptr< std_pmr_memory_resource > , mut _a1 : std_memory_order , ) -> Ptr< std_pmr_memory_resource > { let this = this.as_pointer(); return ::libcc2rs::atomic_exchange(( { std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::__object ( LvalueRef::bind(field_ptr!(this , __base) ) , ) } ) , value ) ;
} }
impl Default for std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { fn default() -> Self { { std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { __base : <std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ >::default() , } } } }
impl std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub  fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<Ptr< std_pmr_memory_resource > >, ) { let value = value.as_pointer(); std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::constructor_2_1(field_ptr!(this, __base), LvalueRef::bind((value ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ , }
impl Upcast<std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ {  fn upcast(__p: Ptr< std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ > ) -> Ptr< std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ {  fn downcast(__p: Ptr< std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ > ) -> Ptr< std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__>(offset_of_field!(std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__, __base))) } }
impl Upcast<std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_> for std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ {  fn upcast(__p: Ptr< std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ > ) -> Ptr< std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {  fn downcast(__p: Ptr< std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ > ) -> Ptr< std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__>(offset_of_field!(std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__, __base)).derived_ptr::<std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__>(offset_of_field!(std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__, __base))) } }
impl std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { fn default() -> Self { { std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { __base : <std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<std_pmr_memory_resource>,
}
impl std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<Ptr<std_pmr_memory_resource>>) {
        let value = value.as_pointer();
        field!(this, value_).write((value.read()));
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<Ptr<std_pmr_memory_resource>> {
        let this = this.const_cast();
        return (field_ptr!(this, value_));
    }
}
impl Default for std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
                value_: Ptr::<std_pmr_memory_resource>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_atomic_std_pmr_memory_resource_ptr_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ , }
impl Upcast<std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std_atomic_std_pmr_memory_resource_ptr_ {  fn upcast(__p: Ptr< std_atomic_std_pmr_memory_resource_ptr_ > ) -> Ptr< std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_atomic_std_pmr_memory_resource_ptr_> for std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ {  fn downcast(__p: Ptr< std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ > ) -> Ptr< std_atomic_std_pmr_memory_resource_ptr_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_atomic_std_pmr_memory_resource_ptr_>(offset_of_field!(std_atomic_std_pmr_memory_resource_ptr_, __base))) } }
impl Upcast<std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std_atomic_std_pmr_memory_resource_ptr_ {  fn upcast(__p: Ptr< std_atomic_std_pmr_memory_resource_ptr_ > ) -> Ptr< std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std_atomic_std_pmr_memory_resource_ptr_> for std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ {  fn downcast(__p: Ptr< std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ > ) -> Ptr< std_atomic_std_pmr_memory_resource_ptr_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__>(offset_of_field!(std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__, __base)).derived_ptr::<std_atomic_std_pmr_memory_resource_ptr_>(offset_of_field!(std_atomic_std_pmr_memory_resource_ptr_, __base))) } }
impl Upcast<std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_>
    for std_atomic_std_pmr_memory_resource_ptr_
{
    fn upcast(
        __p: Ptr<std_atomic_std_pmr_memory_resource_ptr_>,
    ) -> Ptr<std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std_atomic_std_pmr_memory_resource_ptr_>
    for std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_>,
    ) -> Ptr<std_atomic_std_pmr_memory_resource_ptr_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__>(offset_of_field!(std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__, __base)).derived_ptr::<std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__>(offset_of_field!(std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__, __base)).derived_ptr::<std_atomic_std_pmr_memory_resource_ptr_>(offset_of_field!(std_atomic_std_pmr_memory_resource_ptr_, __base)))
    }
}
impl std_atomic_std_pmr_memory_resource_ptr_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: Ptr<std_pmr_memory_resource>) {
        let value: Value<Ptr<std_pmr_memory_resource>> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::constructor_2_1(field_ptr!(this, __base), LvalueRef::bind(value .as_pointer() )) ;
    }
}
impl Default for std_atomic_std_pmr_memory_resource_ptr_ {
    fn default() -> Self {
        {
            std_atomic_std_pmr_memory_resource_ptr_ { __base : <std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ >::default() , }
        }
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
            if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                return Some(Box::new(__p.clone()));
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
impl Polymorphic for std_pmr_memory_resource {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_pmr_memory_resource>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
        return ({
            std_pmr_memory_resource::do_allocate_virtual(
                LvalueRef::bind(this.clone()),
                bytes,
                alignment,
            )
        });
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut memory: AnyPtr,
        mut bytes: usize,
        mut alignment: usize,
    ) {
        let this = this.as_pointer();
        ({
            std_pmr_memory_resource::do_deallocate_virtual(
                LvalueRef::bind(this.clone()),
                (memory).clone(),
                bytes,
                alignment,
            )
        });
    }
    pub fn is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_pmr_memory_resource::do_is_equal_virtual(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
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
pub fn operator_eq_102(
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
            if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_pmr_memory_resource> for std_pmr___cpp2rust_new_delete_resource {
    fn upcast(__p: Ptr<std_pmr___cpp2rust_new_delete_resource>) -> Ptr<std_pmr_memory_resource> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_pmr___cpp2rust_new_delete_resource> for std_pmr_memory_resource {
    fn downcast(__p: Ptr<std_pmr_memory_resource>) -> Ptr<std_pmr___cpp2rust_new_delete_resource> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_pmr___cpp2rust_new_delete_resource>(offset_of_field!(
                std_pmr___cpp2rust_new_delete_resource,
                __base
            ))
        })
    }
}
impl Polymorphic for std_pmr___cpp2rust_new_delete_resource {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_pmr___cpp2rust_new_delete_resource>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
        if (alignment > (16_u64 as usize)) {
            return libcc2rs::c_malloc((bytes));
        }
        return libcc2rs::c_malloc((bytes));
    }
    fn do_deallocate(
        this: LvalueRef<Self>,
        mut memory: AnyPtr,
        mut _a1: usize,
        mut alignment: usize,
    ) {
        let this = this.as_pointer();
        if (alignment > (16_u64 as usize)) {
            libcc2rs::c_free(((memory).clone()));
        } else {
            libcc2rs::c_free(((memory).clone()));
        }
    }
    fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ((field_ptr!(this, __base)) == (other));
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_pmr_memory_resource::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_pmr___cpp2rust_null_resource {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_pmr_memory_resource,
}
impl std_pmr___cpp2rust_null_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable =
        std_pmr_memory_resource_VTable {
            __type: TypeInfo::of::<std_pmr___cpp2rust_null_resource>(
                c"NSt3pmr24__cpp2rust_null_resourceE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std_pmr___cpp2rust_null_resource>(
                    offset_of_field!(std_pmr___cpp2rust_null_resource, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std_pmr___cpp2rust_null_resource>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std_pmr___cpp2rust_null_resource>(
                    offset_of_field!(std_pmr___cpp2rust_null_resource, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std_pmr___cpp2rust_null_resource>(
                    offset_of_field!(std_pmr___cpp2rust_null_resource, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            do_allocate: |__this, __a0, __a1| {
                std_pmr___cpp2rust_null_resource::do_allocate(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std_pmr___cpp2rust_null_resource>(
                            offset_of_field!(std_pmr___cpp2rust_null_resource, __base),
                        ),
                    ),
                    __a0,
                    __a1,
                )
            },
            do_deallocate: |__this, __a0, __a1, __a2| {
                std_pmr___cpp2rust_null_resource::do_deallocate(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std_pmr___cpp2rust_null_resource>(
                            offset_of_field!(std_pmr___cpp2rust_null_resource, __base),
                        ),
                    ),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            do_is_equal: |__this, __a0| {
                std_pmr___cpp2rust_null_resource::do_is_equal(
                    LvalueRef::bind(
                        (__this.const_cast()).derived_ptr::<std_pmr___cpp2rust_null_resource>(
                            offset_of_field!(std_pmr___cpp2rust_null_resource, __base),
                        ),
                    ),
                    __a0,
                )
            },
        };
    pub fn do_allocate_virtual(
        this: LvalueRef<std_pmr___cpp2rust_null_resource>,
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
        this: LvalueRef<std_pmr___cpp2rust_null_resource>,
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
        this: LvalueRef<Const<std_pmr___cpp2rust_null_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<std_pmr_memory_resource> for std_pmr___cpp2rust_null_resource {
    fn upcast(__p: Ptr<std_pmr___cpp2rust_null_resource>) -> Ptr<std_pmr_memory_resource> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_pmr___cpp2rust_null_resource> for std_pmr_memory_resource {
    fn downcast(__p: Ptr<std_pmr_memory_resource>) -> Ptr<std_pmr___cpp2rust_null_resource> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_pmr___cpp2rust_null_resource>(offset_of_field!(
                std_pmr___cpp2rust_null_resource,
                __base
            ))
        })
    }
}
impl Polymorphic for std_pmr___cpp2rust_null_resource {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_pmr___cpp2rust_null_resource>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_pmr___cpp2rust_null_resource {
    fn delete_virtual(__p: Ptr<std_pmr___cpp2rust_null_resource>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_pmr___cpp2rust_null_resource {
    fn destroy_virtual(this: LvalueRef<std_pmr___cpp2rust_null_resource>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_pmr___cpp2rust_null_resource {
    fn do_allocate(this: LvalueRef<Self>, mut _a0: usize, mut _a1: usize) -> AnyPtr {
        let this = this.as_pointer();
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_alloc as ZeroInitialization>::zero_init());
                std_bad_alloc::constructor_1(__p.clone());
                __p
            },
            "bad_alloc",
            [
                ("St9bad_alloc", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
            ],
        );
        panic!("ub: non-void function does not return a value")
    }
    fn do_deallocate(this: LvalueRef<Self>, mut _a0: AnyPtr, mut _a1: usize, mut _a2: usize) {
        let this = this.as_pointer();
    }
    fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ((field_ptr!(this, __base)) == (other));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_pmr___cpp2rust_null_resource>>) {
        let _a0 = _a0.const_cast();
        std_pmr_memory_resource::constructor_2(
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
            .write(VPtr::new(&std_pmr___cpp2rust_null_resource::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_pmr___cpp2rust_null_resource>) {
        let _a0 = _a0.as_pointer();
        std_pmr_memory_resource::constructor_2(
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
            .write(VPtr::new(&std_pmr___cpp2rust_null_resource::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_pmr_memory_resource::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_pmr___cpp2rust_null_resource::__VTABLE_0));
    }
}
pub fn new_delete_resource_103() -> Ptr<std_pmr_memory_resource> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    resource_104_guard.init(|| {
        let __static: Value<Ptr<std_pmr_memory_resource>> = Rc::new(RefCell::new(
            ({
                let __p = Ptr::alloc(
                    <std_pmr___cpp2rust_new_delete_resource as ZeroInitialization>::zero_init(),
                );
                std_pmr___cpp2rust_new_delete_resource::constructor_1(__p.clone());
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
        ));
        libcc2rs::put_static_value(__static);
        let _ = resource_104.with(|_| ());
    });
    return (*resource_104.with(Value::clone).borrow()).clone();
}
pub fn null_memory_resource_105() -> Ptr<std_pmr_memory_resource> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    resource_106_guard.init(|| {
        let __static: Value<Ptr<std_pmr_memory_resource>> = Rc::new(RefCell::new(
            ({
                let __p = Ptr::alloc(
                    <std_pmr___cpp2rust_null_resource as ZeroInitialization>::zero_init(),
                );
                std_pmr___cpp2rust_null_resource::constructor_1(__p.clone());
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
        ));
        libcc2rs::put_static_value(__static);
        let _ = resource_106.with(|_| ());
    });
    return (*resource_106.with(Value::clone).borrow()).clone();
}
pub fn __cpp2rust_default_resource_107() -> LvalueRef<std_atomic_std_pmr_memory_resource_ptr_> {
    let _ = resource_108.with(|_| ());
    return LvalueRef::bind(resource_108.with(|v| v.as_pointer()));
}
pub fn get_default_resource_85() -> Ptr<std_pmr_memory_resource> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return ({
        std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::load ( LvalueRef::bind(field_ptr!(field_ptr!((( { __cpp2rust_default_resource_107 ( ) } ) ).as_pointer() , __base) , __base) ) , memory_order_seq_cst_100 .with(|rc| *rc.borrow()) , )
    });
}
pub fn set_default_resource_109(
    mut resource: Ptr<std_pmr_memory_resource>,
) -> Ptr<std_pmr_memory_resource> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return ({
        std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::exchange ( LvalueRef::bind(field_ptr!(field_ptr!((( { __cpp2rust_default_resource_107 ( ) } ) ).as_pointer() , __base) , __base) ) , if ( resource ).is_null() { ( { new_delete_resource_103 ( ) } ) } else { (resource ).clone() } , memory_order_seq_cst_100 .with(|rc| *rc.borrow()) , )
    });
}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ {}
pub fn operator_eq_59(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        operator_eq_102(
            LvalueRef::bind(
                ({ std_pmr_polymorphic_allocator_char_::resource(LvalueRef::bind((a).clone())) }),
            ),
            LvalueRef::bind(
                ({ std_pmr_polymorphic_allocator_char_::resource(LvalueRef::bind((b).clone())) }),
            ),
        )
    });
}
pub fn operator_eq_61(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        operator_eq_102(
            LvalueRef::bind(
                ({ std_pmr_polymorphic_allocator_int_::resource(LvalueRef::bind((a).clone())) }),
            ),
            LvalueRef::bind(
                ({ std_pmr_polymorphic_allocator_int_::resource(LvalueRef::bind((b).clone())) }),
            ),
        )
    });
}
pub fn operator_eq_63(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        operator_eq_102(
            LvalueRef::bind(
                ({
                    std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::resource ( LvalueRef::bind((a ).clone()) , )
                }),
            ),
            LvalueRef::bind(
                ({
                    std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::resource ( LvalueRef::bind((b ).clone()) , )
                }),
            ),
        )
    });
}
pub fn operator_eq_67(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        operator_eq_102(
            LvalueRef::bind(
                ({
                    std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::resource ( LvalueRef::bind((a ).clone()) , )
                }),
            ),
            LvalueRef::bind(
                ({
                    std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::resource ( LvalueRef::bind((b ).clone()) , )
                }),
            ),
        )
    });
}
pub fn operator_eq_65(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        operator_eq_102(
            LvalueRef::bind(
                ({
                    std_pmr_polymorphic_allocator_std_pair_const_int__int__::resource(
                        LvalueRef::bind((a).clone()),
                    )
                }),
            ),
            LvalueRef::bind(
                ({
                    std_pmr_polymorphic_allocator_std_pair_const_int__int__::resource(
                        LvalueRef::bind((b).clone()),
                    )
                }),
            ),
        )
    });
}
libcc2rs::shared_static!(
    static resource_104: Value<Ptr<std_pmr_memory_resource>> = libcc2rs::take_static_value();
);
static resource_104_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
libcc2rs::shared_static!(
    static resource_106: Value<Ptr<std_pmr_memory_resource>> = libcc2rs::take_static_value();
);
static resource_106_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
libcc2rs::shared_static!(
    static resource_108: Value<std_atomic_std_pmr_memory_resource_ptr_> = {
        let __v: Value<std_atomic_std_pmr_memory_resource_ptr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_atomic_std_pmr_memory_resource_ptr_::constructor_2(
            __v.as_pointer(),
            ({ new_delete_resource_103() }),
        );
        __v
    };
);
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
impl Upcast<std_logic_error> for std_length_error {
    fn upcast(__p: Ptr<std_length_error>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_length_error> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_length_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base))
        })
    }
}
impl Upcast<std_exception> for std_length_error {
    fn upcast(__p: Ptr<std_length_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_length_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_length_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base))
        })
    }
}
impl Polymorphic for std_length_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_length_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_length_error>) {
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_exception> for std_runtime_error {
    fn upcast(__p: Ptr<std_runtime_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_runtime_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
        })
    }
}
impl Polymorphic for std_runtime_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_runtime_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, __what).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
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
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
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
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return Some(Box::new(__p.clone()));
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
impl Polymorphic for std_error_category {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_error_category>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
        return (this == (other));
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
        ({
            std_error_condition::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ generic_category_110() }).const_cast()),
            )
        });
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.value_);
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.category_.clone()));
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({
            std_error_category::message_virtual(
                LvalueRef::bind(this.with(|__s| __s.category_.clone())),
                __return.clone(),
                this.with(|__s| __s.value_),
            )
        });
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.value_) != 0);
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        {
            std_error_condition {
                value_: 0,
                category_: (({ generic_category_110() }).const_cast()),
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
        ({
            std_error_code::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ system_category_111() }).const_cast()),
            )
        });
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.value_);
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.category_.clone()));
    }
    pub fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.const_cast();
        return ({
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(this.with(|__s| __s.category_.clone())),
                this.with(|__s| __s.value_),
            )
        });
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({
            std_error_category::message_virtual(
                LvalueRef::bind(this.with(|__s| __s.category_.clone())),
                __return.clone(),
                this.with(|__s| __s.value_),
            )
        });
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.value_) != 0);
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        {
            std_error_code {
                value_: 0,
                category_: (({ system_category_111() }).const_cast()),
            }
        }
    }
}
pub fn operator_eq_112(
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
    }) && ({ ({ std_error_condition::value(LvalueRef::bind((a).clone())) }) } == {
        ({ std_error_condition::value(LvalueRef::bind((b).clone())) })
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
            temporary!(__tmp_23: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_23 = Rc::new(RefCell::new(
                        ({
                            std_error_category::default_error_condition_virtual(
                                LvalueRef::bind(this.clone()),
                                code,
                            )
                        })
                    ))
                );
                operator_eq_112(
                    LvalueRef::bind(__tmp_23.as_pointer()),
                    LvalueRef::bind((condition).clone()),
                )
            })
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
        }) && ({ ({ std_error_code::value(LvalueRef::bind((code).clone())) }) } == {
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
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_error_category> for std___cpp2rust_generic_category {
    fn upcast(__p: Ptr<std___cpp2rust_generic_category>) -> Ptr<std_error_category> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_generic_category> for std_error_category {
    fn downcast(__p: Ptr<std_error_category>) -> Ptr<std___cpp2rust_generic_category> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_generic_category {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_generic_category>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
            let mut __bytes = (libcc2rs::c_strerror((code))).to_c_bytes();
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
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_error_category> for std___cpp2rust_system_category {
    fn upcast(__p: Ptr<std___cpp2rust_system_category>) -> Ptr<std_error_category> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_system_category> for std_error_category {
    fn downcast(__p: Ptr<std_error_category>) -> Ptr<std___cpp2rust_system_category> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_system_category {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_system_category>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
            let mut __bytes = (libcc2rs::c_strerror((code))).to_c_bytes();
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
        return {
            let __v: Value<std_error_condition> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_condition::constructor_2(
                __v.as_pointer(),
                code,
                LvalueRef::bind(({ generic_category_110() }).const_cast()),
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
pub fn generic_category_110() -> LvalueRef<Const<std_error_category>> {
    let _ = category_113.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_113.with(|v| v.as_pointer()), __base));
}
pub fn system_category_111() -> LvalueRef<Const<std_error_category>> {
    let _ = category_114.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_114.with(|v| v.as_pointer()), __base));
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
impl Upcast<std_runtime_error> for std_system_error {
    fn upcast(__p: Ptr<std_system_error>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_system_error> for std_runtime_error {
    fn downcast(__p: Ptr<std_runtime_error>) -> Ptr<std_system_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
        })
    }
}
impl Upcast<std_exception> for std_system_error {
    fn upcast(__p: Ptr<std_system_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_system_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_system_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
        })
    }
}
impl Polymorphic for std_system_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_system_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
            temporary!(__tmp_24: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_24,
                    ({
                        std_error_code::message(
                            LvalueRef::bind(code.as_pointer()),
                            __tmp_24.as_pointer(),
                        )
                    })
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
    pub fn constructor_2(this: Ptr<Self>, code: std_error_code, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_26: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_25: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_25 = Rc::new(RefCell::new({
                        let mut __s = ({
                            let mut r = ({ (*what.upgrade().deref()).clone() });
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        });
                        __s.append_chars(
                            (*temporary!(
                                __tmp_26,
                                ({
                                    std_error_code::message(
                                        LvalueRef::bind(code.as_pointer()),
                                        __tmp_26.as_pointer(),
                                    )
                                })
                            )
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
            temporary!(__tmp_27: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_27 = Rc::new(RefCell::new({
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
            temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                    __tmp_28 = Rc::new(RefCell::new({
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
        std_runtime_error::constructor_4(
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
        field!(this, code_).write(_a0.with(|__s| __s.code_.clone()));
    }
    pub fn constructor_9(this: Ptr<Self>, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_5(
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
libcc2rs::shared_static!(
    static category_113: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_113.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    static category_114: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_114.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_list_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub previous: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        {
            std___cpp2rust_list_link {
                next: Ptr::<std___cpp2rust_list_link>::null(),
                previous: Ptr::<std___cpp2rust_list_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, args: Ptr< i8 > , ) { let allocator = allocator.const_cast(); field!(this, __base).write(<std___cpp2rust_list_link >::default() ); ( { std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______const_char__ref_arr47arr ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , (args ).clone() , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_2_2(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) { let allocator = allocator.const_cast(); let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_list_link >::default() ); ( { std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    #[byte_size(40)]
    pub value: std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > ) -> Ptr< std___cpp2rust_list_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___> for std___cpp2rust_list_link {  fn downcast(__p: Ptr< std___cpp2rust_list_link > ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base))) } }
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(field_ptr!(this, value), LvalueRef::bind(field_ptr!(_a0 , value) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_4(field_ptr!(this, value), RvalueRef::bind(field_ptr!(_a0 , value) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_list_node_int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__const_int_ref ( LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) );
    }
}
impl std___cpp2rust_list_node_int_ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
        args: RvalueRef<i32>,
    ) {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_list_node_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    pub value: i32,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_int_ {
    fn upcast(__p: Ptr<std___cpp2rust_list_node_int_>) -> Ptr<std___cpp2rust_list_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_list_node_int_> for std___cpp2rust_list_link {
    fn downcast(__p: Ptr<std___cpp2rust_list_link>) -> Ptr<std___cpp2rust_list_node_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                std___cpp2rust_list_node_int_,
                __base
            ))
        })
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false_ { pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_list_link > , ) { field!(this, __link_).write((link ).clone() ); } }
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false_ { type DifferenceType = isize ; type ValueType = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ; type Pointer = Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > ; type Reference = LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { }
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { type DifferenceType = isize ; type ValueType = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ; type Pointer = Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > ; type Reference = LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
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
pub struct std___cpp2rust_list_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_115(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { #[offset(0)] #[byte_size(8)] end_ : Ptr< std___cpp2rust_list_link > , #[offset(8)] size_ : usize , #[offset(16)] #[byte_size(8)] allocator_ : std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , }
impl std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let allocator = allocator.const_cast(); field!(this, end_).write(Ptr::alloc( <std___cpp2rust_list_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(allocator.read() ); ( { std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn front_36 ( this: LvalueRef<Self> , ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > { let this = this.as_pointer(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . end_ .clone()) .with(|__s| __s . next .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base))) , value) ) ;
} pub fn back_38 ( this: LvalueRef<Self> , ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > { let this = this.as_pointer(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . end_ .clone()) .with(|__s| __s . previous .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base))) , value) ) ;
} pub fn push_back_44 ( this: LvalueRef<Self> , value: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) { let this = this.as_pointer(); let value = value.const_cast(); ( { std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::__link ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . end_ .clone()) , (( { std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::__new_75_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_list_link > = this .with(|__s| __s . end_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ({ (link ).clone() } != { this .with(|__s| __s . end_ .clone())  }) { let mut next : Ptr< std___cpp2rust_list_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base))) , ) } ) ;
link = (next ).clone() ;
} ( { std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} fn __delete ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , ) { let this = this.as_pointer(); ( { __cpp2rust_delete_37 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . end_ .clone()) , next) .write( this .with(|__s| __s . end_ .clone()) ) ;
field!(this .with(|__s| __s . end_ .clone()) , previous) .write( this .with(|__s| __s . end_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __link ( this: LvalueRef<Self> , mut next : Ptr< std___cpp2rust_list_link > , mut link : Ptr< std___cpp2rust_list_link > , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false_ { let this = this.as_pointer(); field!(link , next) .write( (next ).clone() ) ;
field!(link , previous) .write( next .with(|__s| __s . previous .clone()) ) ;
field!(next .with(|__s| __s . previous .clone()) , next) .write( (link ).clone() ) ;
field!(next , previous) .write( (link ).clone() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false_::constructor_2(__v.as_pointer(), (link ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn emplace_back_46_const_char__ref_arr47arr ( this: LvalueRef<Self> , args : Ptr< i8 > , ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > { let this = this.as_pointer(); ( { std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::__link ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . end_ .clone()) , (( { std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::__new_75_const_char__ref_arr47arr ( LvalueRef::bind(this.clone()) , (args ).clone() , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
return LvalueRef ::bind ( (( { std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::back_38 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) ;
} fn __new_75_const_char__ref_arr47arr ( this: LvalueRef<Self> , args : Ptr< i8 > , ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > { let this = this.as_pointer(); return ( { __cpp2rust_new_node_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (args ).clone() , ) } ) ;
} fn __new_75_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( this: LvalueRef<Self> , args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > { let this = this.as_pointer(); let args = args.const_cast(); return ( { __cpp2rust_new_node_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} }
impl Destructible for std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . end_ .clone()) .delete() ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_int__std_pmr_polymorphic_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(8)]
    allocator_: std_pmr_polymorphic_allocator_int_,
}
impl std_list_int__std_pmr_polymorphic_allocator_int__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(allocator.read());
        ({
            std_list_int__std_pmr_polymorphic_allocator_int__::__reset(LvalueRef::bind(
                this.clone(),
            ))
        });
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(allocator.read());
        ({
            std_list_int__std_pmr_polymorphic_allocator_int__::__reset(LvalueRef::bind(
                this.clone(),
            ))
        });
        {
            temporary!(__tmp_29: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_list_int__std_pmr_polymorphic_allocator_int__::insert_52_const_int_ptr_0(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_29 = Rc::new(RefCell::new(
                                    ({
                                        std_list_int__std_pmr_polymorphic_allocator_int__::end_22(
                                            LvalueRef::bind(this.clone()),
                                        )
                                    })
                                ))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    ({ (*values.upgrade().deref()).begin() }),
                    ({ (*values.upgrade().deref()).end() }),
                )
            })
        };
    }
    pub fn get_allocator(this: LvalueRef<Const<Self>>) -> std_pmr_polymorphic_allocator_int_ {
        let this = this.const_cast();
        return this.with(|__s| __s.allocator_.clone());
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone())
                    .with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn push_back_44(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        ({
            std_list_int__std_pmr_polymorphic_allocator_int__::__link(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.end_.clone()),
                ({
                    std_list_int__std_pmr_polymorphic_allocator_int__::__new_75_const_int_ref(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((value).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        });
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std_list_int__std_pmr_polymorphic_allocator_int__::__link(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.end_.clone()),
                ({
                    std_list_int__std_pmr_polymorphic_allocator_int__::__new_75_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> = this
            .with(|__s| __s.end_.clone())
            .with(|__s| __s.next.clone());
        'loop_: while ({ (link).clone() } != { this.with(|__s| __s.end_.clone()) }) {
            let mut next: Ptr<std___cpp2rust_list_link> = link.with(|__s| __s.next.clone());
            ({
                std_list_int__std_pmr_polymorphic_allocator_int__::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                            std___cpp2rust_list_node_int_,
                            __base
                        ))
                    }),
                )
            });
            link = (next).clone();
        }
        ({
            std_list_int__std_pmr_polymorphic_allocator_int__::__reset(LvalueRef::bind(
                this.clone(),
            ))
        });
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_int_>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_49(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        });
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_int__std_pmr_polymorphic_allocator_int__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({
            __cpp2rust_same_allocator_60(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        }) {
            swap(
                (field_ptr!(this, end_)).bind_lvalue(),
                (field_ptr!(other, end_)).bind_lvalue(),
            );
            swap(
                ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            );
            return;
        }
        {
            let position: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(
                ({
                    std_list_int__std_pmr_polymorphic_allocator_int__::begin_19(LvalueRef::bind(
                        (other).clone(),
                    ))
                }),
            ));
            'loop_: while {
                temporary!(__tmp_30: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                !({
                    temporary!(
                        __tmp_30 = Rc::new(RefCell::new(
                            ({
                                std_list_int__std_pmr_polymorphic_allocator_int__::end_22(
                                    LvalueRef::bind((other).clone()),
                                )
                            })
                        ))
                    );
                    operator_eq_115(
                        LvalueRef::bind(position.as_pointer()),
                        LvalueRef::bind(__tmp_30.as_pointer()),
                    )
                })
            } {
                'for_body: {
                    ({
                        std_list_int__std_pmr_polymorphic_allocator_int__::push_back_45(
                            LvalueRef::bind(this.clone()),
                            RvalueRef::bind(
                                ({
                                    std___cpp2rust_list_iterator_int__false_::operator_deref(
                                        LvalueRef::bind(position.as_pointer()),
                                    )
                                })
                                .as_pointer(),
                            ),
                        )
                    });
                }
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    position.as_pointer(),
                ));
            }
        }
        ({
            std_list_int__std_pmr_polymorphic_allocator_int__::clear(LvalueRef::bind(
                (other).clone(),
            ))
        });
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this.with(|__s| __s.end_.clone()), next).write(this.with(|__s| __s.end_.clone()));
        field!(this.with(|__s| __s.end_.clone()), previous)
            .write(this.with(|__s| __s.end_.clone()));
        field!(this, size_).write(0_usize);
    }
    fn __link(
        this: LvalueRef<Self>,
        mut next: Ptr<std___cpp2rust_list_link>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(next.with(|__s| __s.previous.clone()));
        field!(next.with(|__s| __s.previous.clone()), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn insert_52_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let mut before: Ptr<std___cpp2rust_list_link> =
            position.__link_.with(|__s| __s.previous.clone());
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            ({
                std_list_int__std_pmr_polymorphic_allocator_int__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_int__std_pmr_polymorphic_allocator_int__::__new_75_const_int_ref(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind((first).clone()),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            });
            first.prefix_inc();
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                before.with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_node_26(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    fn __new_75_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_node_27(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
}
impl Destructible for std_list_int__std_pmr_polymorphic_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_list_int__std_pmr_polymorphic_allocator_int__::clear(LvalueRef::bind(this.clone()))
        });
        this.with(|__s| __s.end_.clone()).delete();
    }
}
impl MoveAssignable for std_list_int__std_pmr_polymorphic_allocator_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_int__std_pmr_polymorphic_allocator_int__>,
    ) -> LvalueRef<std_list_int__std_pmr_polymorphic_allocator_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            ({
                std_list_int__std_pmr_polymorphic_allocator_int__::clear(LvalueRef::bind(
                    this.clone(),
                ))
            });
            if ({
                __cpp2rust_takes_memory_68(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    __cpp2rust_move_allocator_73(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                });
                swap(
                    (field_ptr!(this, end_)).bind_lvalue(),
                    (field_ptr!(other, end_)).bind_lvalue(),
                );
                swap(
                    ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                    ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                );
            } else {
                ({
                    std_list_int__std_pmr_polymorphic_allocator_int__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ {}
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
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_3_1(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args_2: RvalueRef<std___cpp2rust_mapped >, args_3: RvalueRef<i32 >, ) { let allocator = allocator.const_cast(); let args_2 = args_2.as_pointer(); let args_3 = args_3.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); ( { std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , { (*args_2.upgrade().deref())  } , RvalueRef ::bind ( (args_3 ).clone() ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_3_2(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args_2: RvalueRef<std___cpp2rust_mapped >, args_3: RvalueRef<i32 >, args_4: Ptr< i8 > , ) { let allocator = allocator.const_cast(); let args_2 = args_2.as_pointer(); let args_3 = args_3.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); ( { std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int_const_char__ref_arr4arr ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , { (*args_2.upgrade().deref())  } , RvalueRef ::bind ( (args_3 ).clone() ) , (args_4 ).clone() , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_3_3(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args_2: RvalueRef<std___cpp2rust_mapped >, args_3: RvalueRef<i32 >, args_4: Ptr< i8 > , ) { let allocator = allocator.const_cast(); let args_2 = args_2.as_pointer(); let args_3 = args_3.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); ( { std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int_const_char__ref_arr6arr ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , { (*args_2.upgrade().deref())  } , RvalueRef ::bind ( (args_3 ).clone() ) , (args_4 ).clone() , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_3_4(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args: RvalueRef<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) >, ) { let allocator = allocator.const_cast(); let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); ( { std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_5_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_3_5(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args: LvalueRef<Const<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) >>, ) { let allocator = allocator.const_cast(); let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); ( { std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_3_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(80)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(48)]
    pub value: (
        Value<i32>,
        Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    ),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ {  fn upcast(__p: Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > ) -> Ptr< std___cpp2rust_tree_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tree_link {  fn downcast(__p: Ptr< std___cpp2rust_tree_link > ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base))) } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__const_int_ref ( LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) );
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_3_2(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
        args: RvalueRef<i32>,
    ) {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(( { std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_node_int_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    pub value: i32,
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_int_ {
    fn upcast(__p: Ptr<std___cpp2rust_tree_node_int_>) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_int_> for std___cpp2rust_tree_link {
    fn downcast(__p: Ptr<std___cpp2rust_tree_link>) -> Ptr<std___cpp2rust_tree_node_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(
                std___cpp2rust_tree_node_int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        args_2: RvalueRef<std___cpp2rust_mapped>,
        args_3: LvalueRef<Const<i32>>,
    ) {
        let allocator = allocator.const_cast();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        ({
            std___cpp2rust_using_allocator_std_pair_const_int__int__::make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_ref ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , { (*args_2.upgrade().deref())  } , LvalueRef ::bind ( (args_3 ).clone() ) , )
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_3_2(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
    ) {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        ({
            std___cpp2rust_using_allocator_std_pair_const_int__int__::make_3_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_int ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , )
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_3_3(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        args: RvalueRef<(Value<i32>, Value<i32>)>,
    ) {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        ({
            std___cpp2rust_using_allocator_std_pair_const_int__int__::make_5_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_int ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__int__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__int__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ))
        })
    }
}
pub fn __cpp2rust_tree_next_116(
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
pub fn __cpp2rust_tree_previous_117(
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
pub fn __cpp2rust_tree_replace_118(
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
pub fn __cpp2rust_tree_rotate_left_119(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_118((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_120(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_118((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_121(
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
                ({ __cpp2rust_tree_rotate_left_119((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_120((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_120((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_119((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ > { let this = this.as_pointer(); let __rhs = ( { __cpp2rust_tree_next_116 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
let __rhs = ( { __cpp2rust_tree_next_116 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) ; type Pointer = Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > ; type Reference = LvalueRef<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) ; type Pointer = Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > ; type Reference = LvalueRef<Const<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(
                    std___cpp2rust_tree_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_116(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_int__true_ = (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_116(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_int__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_int__true_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_116(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_116(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_122(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_123(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_124(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ { #[offset(0)] #[byte_size(8)] header_ : Ptr< std___cpp2rust_tree_link > , #[offset(8)] size_ : usize , #[offset(16)] #[byte_size(1)] compare_ : std_less_int_ , #[offset(24)] #[byte_size(8)] allocator_ : std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , }
impl std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ { pub  fn constructor_3(this: Ptr<Self>, allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let allocator = allocator.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(allocator.read() ); ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(( { __cpp2rust_copied_54 ( LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ); ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(other.with(|__s| __s . allocator_ .clone()) ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn insert_38 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_>, Value<bool>) > , value: RvalueRef<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__new_75_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_39 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_62 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_31: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_31 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_122 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_31.as_pointer() ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_32: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__new_75_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_117 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_121 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_33: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_33, ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_33.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__new_75_const_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int_const_char__ref_arr4arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2 : Ptr< i8 > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , (args_2 ).clone() , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int_const_char__ref_arr6arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2 : Ptr< i8 > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , (args_2 ).clone() , ) } ) ;
} fn __new_75_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_80 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_70 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_75 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(24)]
    #[byte_size(8)]
    allocator_: std_pmr_polymorphic_allocator_int_,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<i32> >, allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_ >>, ) { let values = values.as_pointer(); let allocator = allocator.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(allocator.read() ); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::insert_42_const_int_ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(( { __cpp2rust_copied_56 ( LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(other.with(|__s| __s . allocator_ .clone()) ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_45 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_60 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_34: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_34 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_123 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_34.as_pointer() ) , ) } ) ) } { 'for_body: { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__new_75_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) , ) } ) ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_117 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_121 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); { return { temporary!(__tmp_35: Value<(Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_35, ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_35.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__new_75_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_42_const_int_ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< i32 > , mut last : Ptr< i32 > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__new_75_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , ) } ) ;
first . prefix_inc () ;
} } fn __new_75_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_32 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_82 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_68 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_73 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(24)]
    #[byte_size(8)]
    allocator_: std_pmr_polymorphic_allocator_std_pair_const_int__int__,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ { pub  fn constructor_3(this: Ptr<Self>, allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__ >>, ) { let allocator = allocator.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(allocator.read() ); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(( { __cpp2rust_copied_55 ( LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(other.with(|__s| __s . allocator_ .clone()) ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_51 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_64 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_36: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_36 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_124 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_36.as_pointer() ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_37: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_37 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_117 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_121 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_38: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_38, ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_38.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return ( { __cpp2rust_new_node_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_30 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_31 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_81 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_71 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_76 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______value_compare
{
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______value_compare { }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { #[offset(0)] #[byte_size(32)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_> for std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ {  fn upcast(__p: Ptr< std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____> for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ > ) -> Ptr< std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____>(offset_of_field!(std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____, __base))) } }
impl std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_40: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_39: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_39 = Rc::new(RefCell::new(((*((*temporary!(__tmp_40, ( { std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_40.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_7(this: Ptr<Self>, __a0: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let __a0 = __a0.const_cast(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::constructor_3(field_ptr!(this, __base), LvalueRef::bind((__a0 ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn emplace_7_int_const_char__ref_arr4arr_0 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_>, Value<bool>) > , key: RvalueRef<i32 >, value : Ptr< i8 > , ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::__try_emplace_12_int_const_char__ref_arr4arr ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , (value ).clone() , ) } ) ;
return ;
;
} pub fn try_emplace_9_const_char__ref_arr6arr ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_>, Value<bool>) > , key: RvalueRef<i32 >, args : Ptr< i8 > , ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::__try_emplace_12_int_const_char__ref_arr6arr ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , (args ).clone() , ) } ) ;
return ;
;
} pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_>, Value<bool>) > , key: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::__try_emplace_12_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_>, Value<bool>) > , key: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_41: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_41 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_41.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} fn __try_emplace_12_int_const_char__ref_arr4arr ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_>, Value<bool>) > , key: RvalueRef<i32 >, args : Ptr< i8 > , ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_42: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_42 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__new_75_struct_std___cpp2rust_mapped_int_const_char__ref_arr4arr ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_42.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , (args ).clone() , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} fn __try_emplace_12_int_const_char__ref_arr6arr ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_>, Value<bool>) > , key: RvalueRef<i32 >, args : Ptr< i8 > , ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_43: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_43 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__new_75_struct_std___cpp2rust_mapped_int_const_char__ref_arr6arr ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_43.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , (args ).clone() , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____value_compare
{
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____value_compare { }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(32)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_> for std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ {  fn upcast(__p: Ptr< std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___> for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ > ) -> Ptr< std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___>(offset_of_field!(std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___, __base))) } }
impl std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ {
    pub fn operator_index_3(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_45: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_44: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_44 = Rc::new(RefCell::new(((*((*temporary!(__tmp_45, ( { std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___::try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_45.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        __a0: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    ) {
        let __a0 = __a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::constructor_3(field_ptr!(this, __base), LvalueRef::bind((__a0 ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        ({
            std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___::__try_emplace_12_const_int_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_46: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_46 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_46.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
}
pub fn __cpp2rust_check_thread_125(mut error: i32) {
    if (error != 0) {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_system_error as ZeroInitialization>::zero_init());
                std_system_error::constructor_4(
                    __p.clone(),
                    error,
                    LvalueRef::bind(({ generic_category_110() }).const_cast()),
                );
                __p
            },
            "system_error",
            [
                ("St12system_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_adopt_lock_t {}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_mutex {
    #[offset(0)]
    #[byte_size(40)]
    mutex_: PthreadMutex,
}
impl std_mutex {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, mutex_).write(Default::default());
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_check_thread_125(libcc2rs::c_pthread_mutex_lock((field_ptr!(this, mutex_))))
        });
    }
    pub fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return (libcc2rs::c_pthread_mutex_trylock((field_ptr!(this, mutex_))) == 0);
    }
    pub fn unlock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_unlock((field_ptr!(this, mutex_)));
    }
    pub fn native_handle(this: LvalueRef<Self>) -> Ptr<PthreadMutex> {
        let this = this.as_pointer();
        return (field_ptr!(this, mutex_));
    }
}
impl Destructible for std_mutex {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_destroy((field_ptr!(this, mutex_)));
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std_lock_guard_std_mutex_ {
    #[offset(0)]
    #[byte_size(8)]
    mutex_: Ptr<std_mutex>,
}
impl std_lock_guard_std_mutex_ {
    pub fn constructor_1(this: Ptr<Self>, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_pointer();
        field!(this, mutex_).write((mutex).clone());
        ({
            std_mutex::lock(LvalueRef::bind(
                (this.with(|__s| __s.mutex_.clone())).clone(),
            ))
        });
    }
}
impl Destructible for std_lock_guard_std_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_mutex::unlock(LvalueRef::bind(
                (this.with(|__s| __s.mutex_.clone())).clone(),
            ))
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
struct std_pmr_monotonic_buffer_resource_Block {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std_pmr_monotonic_buffer_resource_Block>,
    #[offset(8)]
    #[byte_size(8)]
    pub memory: AnyPtr,
    #[offset(16)]
    pub size: usize,
    #[offset(24)]
    pub alignment: usize,
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(72)]
pub struct std_pmr_monotonic_buffer_resource {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_pmr_memory_resource,
    #[offset(8)]
    #[byte_size(8)]
    buffer_: AnyPtr,
    #[offset(16)]
    buffer_size_: usize,
    #[offset(24)]
    #[byte_size(8)]
    position_: AnyPtr,
    #[offset(32)]
    available_: usize,
    #[offset(40)]
    next_size_: usize,
    #[offset(48)]
    initial_size_: usize,
    #[offset(56)]
    #[byte_size(8)]
    blocks_: Ptr<std_pmr_monotonic_buffer_resource_Block>,
    #[offset(64)]
    #[byte_size(8)]
    upstream_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_monotonic_buffer_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable =
        std_pmr_memory_resource_VTable {
            __type: TypeInfo::of::<std_pmr_monotonic_buffer_resource>(
                c"NSt3pmr25monotonic_buffer_resourceE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std_pmr_monotonic_buffer_resource>(
                    offset_of_field!(std_pmr_monotonic_buffer_resource, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std_pmr_monotonic_buffer_resource>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std_pmr_monotonic_buffer_resource>(
                    offset_of_field!(std_pmr_monotonic_buffer_resource, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std_pmr_monotonic_buffer_resource>(
                    offset_of_field!(std_pmr_monotonic_buffer_resource, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            do_allocate: |__this, __a0, __a1| {
                std_pmr_monotonic_buffer_resource::do_allocate(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std_pmr_monotonic_buffer_resource>(
                            offset_of_field!(std_pmr_monotonic_buffer_resource, __base),
                        ),
                    ),
                    __a0,
                    __a1,
                )
            },
            do_deallocate: |__this, __a0, __a1, __a2| {
                std_pmr_monotonic_buffer_resource::do_deallocate(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std_pmr_monotonic_buffer_resource>(
                            offset_of_field!(std_pmr_monotonic_buffer_resource, __base),
                        ),
                    ),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            do_is_equal: |__this, __a0| {
                std_pmr_monotonic_buffer_resource::do_is_equal(
                    LvalueRef::bind(
                        (__this.const_cast()).derived_ptr::<std_pmr_monotonic_buffer_resource>(
                            offset_of_field!(std_pmr_monotonic_buffer_resource, __base),
                        ),
                    ),
                    __a0,
                )
            },
        };
    pub fn do_allocate_virtual(
        this: LvalueRef<std_pmr_monotonic_buffer_resource>,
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
        this: LvalueRef<std_pmr_monotonic_buffer_resource>,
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
        this: LvalueRef<Const<std_pmr_monotonic_buffer_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<std_pmr_memory_resource> for std_pmr_monotonic_buffer_resource {
    fn upcast(__p: Ptr<std_pmr_monotonic_buffer_resource>) -> Ptr<std_pmr_memory_resource> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_pmr_monotonic_buffer_resource> for std_pmr_memory_resource {
    fn downcast(__p: Ptr<std_pmr_memory_resource>) -> Ptr<std_pmr_monotonic_buffer_resource> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_pmr_monotonic_buffer_resource>(offset_of_field!(
                std_pmr_monotonic_buffer_resource,
                __base
            ))
        })
    }
}
impl Polymorphic for std_pmr_monotonic_buffer_resource {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_pmr_monotonic_buffer_resource>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_pmr_monotonic_buffer_resource {
    fn delete_virtual(__p: Ptr<std_pmr_monotonic_buffer_resource>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_pmr_monotonic_buffer_resource {
    fn destroy_virtual(this: LvalueRef<std_pmr_monotonic_buffer_resource>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_pmr_monotonic_buffer_resource {
    pub fn constructor_1(this: Ptr<Self>, mut upstream: Ptr<std_pmr_memory_resource>) {
        std_pmr_monotonic_buffer_resource::constructor_3(
            this.clone(),
            AnyPtr::default(),
            0_usize,
            (upstream).clone(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut initial_size: usize,
        mut upstream: Ptr<std_pmr_memory_resource>,
    ) {
        std_pmr_memory_resource::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_pmr_monotonic_buffer_resource::__VTABLE_0));
        field!(this, buffer_).write(AnyPtr::default());
        field!(this, buffer_size_).write(0_usize);
        field!(this, position_).write(AnyPtr::default());
        field!(this, available_).write(0_usize);
        field!(this, next_size_).write(if (initial_size == 0_usize) {
            1_usize
        } else {
            initial_size
        });
        field!(this, initial_size_).write(this.with(|__s| __s.next_size_));
        field!(this, blocks_).write(Ptr::<std_pmr_monotonic_buffer_resource_Block>::null());
        field!(this, upstream_).write((upstream).clone());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        mut buffer: AnyPtr,
        mut size: usize,
        mut upstream: Ptr<std_pmr_memory_resource>,
    ) {
        std_pmr_memory_resource::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_pmr_monotonic_buffer_resource::__VTABLE_0));
        field!(this, buffer_).write((buffer).clone());
        field!(this, buffer_size_).write(size);
        field!(this, position_).write((buffer).clone());
        field!(this, available_).write(size);
        field!(this, next_size_).write(if (size == 0_usize) {
            128_usize
        } else {
            (size).wrapping_add((size).wrapping_div(2_usize))
        });
        field!(this, initial_size_).write(this.with(|__s| __s.next_size_));
        field!(this, blocks_).write(Ptr::<std_pmr_monotonic_buffer_resource_Block>::null());
        field!(this, upstream_).write((upstream).clone());
    }
    pub fn constructor_4(this: Ptr<Self>) {
        std_pmr_monotonic_buffer_resource::constructor_1(
            this.clone(),
            ({ get_default_resource_85() }),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, mut initial_size: usize) {
        std_pmr_monotonic_buffer_resource::constructor_2(
            this.clone(),
            initial_size,
            ({ get_default_resource_85() }),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_6(this: Ptr<Self>, mut buffer: AnyPtr, mut size: usize) {
        std_pmr_monotonic_buffer_resource::constructor_3(
            this.clone(),
            (buffer).clone(),
            size,
            ({ get_default_resource_85() }),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while !((this.with(|__s| __s.blocks_.clone())).is_null()) {
            let mut next: Ptr<std_pmr_monotonic_buffer_resource_Block> = this
                .with(|__s| __s.blocks_.clone())
                .with(|__s| __s.next.clone());
            ({
                std_pmr_memory_resource::deallocate(
                    LvalueRef::bind(this.with(|__s| __s.upstream_.clone())),
                    this.with(|__s| __s.blocks_.clone())
                        .with(|__s| __s.memory.clone()),
                    this.with(|__s| __s.blocks_.clone()).with(|__s| __s.size),
                    this.with(|__s| __s.blocks_.clone())
                        .with(|__s| __s.alignment),
                )
            });
            this.with(|__s| __s.blocks_.clone()).delete();
            field!(this, blocks_).write((next).clone());
        }
        field!(this, position_).write(this.with(|__s| __s.buffer_.clone()));
        field!(this, available_).write(this.with(|__s| __s.buffer_size_));
        field!(this, next_size_).write(this.with(|__s| __s.initial_size_));
    }
    pub fn upstream_resource(this: LvalueRef<Const<Self>>) -> Ptr<std_pmr_memory_resource> {
        let this = this.const_cast();
        return this.with(|__s| __s.upstream_.clone());
    }
    fn do_allocate(this: LvalueRef<Self>, mut bytes: usize, mut alignment: usize) -> AnyPtr {
        let this = this.as_pointer();
        if (bytes == 0_usize) {
            bytes = 1_usize;
        }
        let mut padding: usize = ({
            std_pmr_monotonic_buffer_resource::__padding(LvalueRef::bind(this.clone()), alignment)
        });
        if ((this.with(|__s| __s.position_.clone())).is_null())
            || ((padding).wrapping_add(bytes) > this.with(|__s| __s.available_))
        {
            let mut size: usize = if (bytes > this.with(|__s| __s.next_size_)) {
                bytes
            } else {
                this.with(|__s| __s.next_size_)
            };
            let mut block_alignment: usize = (if (alignment > 16usize) {
                (alignment as u64)
            } else {
                (16usize as u64)
            } as usize);
            size = ((((size).wrapping_add(block_alignment)).wrapping_sub(1_usize))
                .wrapping_div(block_alignment))
            .wrapping_mul(block_alignment);
            let mut memory: AnyPtr = ({
                std_pmr_memory_resource::allocate(
                    LvalueRef::bind(this.with(|__s| __s.upstream_.clone())),
                    size,
                    block_alignment,
                )
            });
            field!(this, blocks_).write(Ptr::alloc(std_pmr_monotonic_buffer_resource_Block {
                next: this.with(|__s| __s.blocks_.clone()),
                memory: (memory).clone(),
                size: size,
                alignment: block_alignment,
            }));
            field!(this, position_).write((memory).clone());
            field!(this, available_).write(size);
            field!(this, next_size_).write((size).wrapping_add((size).wrapping_div(2_usize)));
            padding = 0_usize;
        }
        let mut allocated: AnyPtr = (this
            .with(|__s| __s.position_.clone())
            .reinterpret_cast::<u8>()
            .offset((padding) as isize))
        .to_any();
        field!(this, position_)
            .write((allocated.reinterpret_cast::<u8>().offset((bytes) as isize)).to_any());
        field!(this, available_).write({
            (this.with(|__s| __s.available_)).wrapping_sub((padding).wrapping_add(bytes))
        });
        return allocated;
    }
    fn do_deallocate(this: LvalueRef<Self>, mut _a0: AnyPtr, mut _a1: usize, mut _a2: usize) {
        let this = this.as_pointer();
    }
    fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ((field_ptr!(this, __base)) == (other));
    }
    fn __padding(this: LvalueRef<Const<Self>>, mut alignment: usize) -> usize {
        let this = this.const_cast();
        let mut over: usize = ((this.with(|__s| __s.position_.clone()).to_int() as u64)
            .wrapping_rem((alignment as u64)) as usize);
        return if (over == 0_usize) {
            0_usize
        } else {
            (alignment).wrapping_sub(over)
        };
    }
}
impl Destructible for std_pmr_monotonic_buffer_resource {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_pmr_monotonic_buffer_resource::__VTABLE_0));
        ({ std_pmr_monotonic_buffer_resource::release(LvalueRef::bind(this.clone())) });
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_pmr_pool_options {
    #[offset(0)]
    pub max_blocks_per_chunk: usize,
    #[offset(8)]
    pub largest_required_pool_block: usize,
}
impl std_pmr_pool_options {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_pmr_pool_options {
    fn default() -> Self {
        {
            std_pmr_pool_options {
                max_blocks_per_chunk: 0_usize,
                largest_required_pool_block: 0_usize,
            }
        }
    }
}
libcc2rs::shared_static!(
    static __max_pools_126: Value<usize> = Rc::new(RefCell::new(20_usize));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
struct std_pmr_unsynchronized_pool_resource_Chunk {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std_pmr_unsynchronized_pool_resource_Chunk>,
    #[offset(8)]
    #[byte_size(8)]
    pub memory: AnyPtr,
    #[offset(16)]
    pub size: usize,
    #[offset(24)]
    pub alignment: usize,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
struct std_pmr_unsynchronized_pool_resource_Free {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std_pmr_unsynchronized_pool_resource_Free>,
    #[offset(8)]
    #[byte_size(8)]
    pub memory: AnyPtr,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
struct std_pmr_unsynchronized_pool_resource_Pool {
    #[offset(0)]
    #[byte_size(8)]
    pub chunks: Ptr<std_pmr_unsynchronized_pool_resource_Chunk>,
    #[offset(8)]
    #[byte_size(8)]
    pub free: Ptr<std_pmr_unsynchronized_pool_resource_Free>,
    #[offset(16)]
    #[byte_size(8)]
    pub position: Ptr<u8>,
    #[offset(24)]
    pub left: usize,
    #[offset(32)]
    pub next_count: usize,
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(848)]
pub struct std_pmr_unsynchronized_pool_resource {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_pmr_memory_resource,
    #[offset(8)]
    #[byte_size(16)]
    options_: std_pmr_pool_options,
    #[offset(24)]
    #[byte_size(8)]
    upstream_: Ptr<std_pmr_memory_resource>,
    #[offset(32)]
    pool_count_: usize,
    #[offset(40)]
    #[byte_size(800)]
    #[array_len(20)]
    pools_: Box<[std_pmr_unsynchronized_pool_resource_Pool]>,
    #[offset(840)]
    #[byte_size(8)]
    large_: Ptr<std_pmr_unsynchronized_pool_resource_Chunk>,
}
impl std_pmr_unsynchronized_pool_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<std_pmr_unsynchronized_pool_resource>(
            c"NSt3pmr28unsynchronized_pool_resourceE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_pmr_unsynchronized_pool_resource>(
                offset_of_field!(std_pmr_unsynchronized_pool_resource, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_pmr_unsynchronized_pool_resource>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_pmr_unsynchronized_pool_resource>(
                offset_of_field!(std_pmr_unsynchronized_pool_resource, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_pmr_unsynchronized_pool_resource>(
                offset_of_field!(std_pmr_unsynchronized_pool_resource, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        do_allocate: |__this, __a0, __a1| {
            std_pmr_unsynchronized_pool_resource::do_allocate(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std_pmr_unsynchronized_pool_resource>(
                        offset_of_field!(std_pmr_unsynchronized_pool_resource, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        do_deallocate: |__this, __a0, __a1, __a2| {
            std_pmr_unsynchronized_pool_resource::do_deallocate(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std_pmr_unsynchronized_pool_resource>(
                        offset_of_field!(std_pmr_unsynchronized_pool_resource, __base),
                    ),
                ),
                __a0,
                __a1,
                __a2,
            )
        },
        do_is_equal: |__this, __a0| {
            std_pmr_unsynchronized_pool_resource::do_is_equal(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std_pmr_unsynchronized_pool_resource>(
                        offset_of_field!(std_pmr_unsynchronized_pool_resource, __base),
                    ),
                ),
                __a0,
            )
        },
    };
    pub fn do_allocate_virtual(
        this: LvalueRef<std_pmr_unsynchronized_pool_resource>,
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
        this: LvalueRef<std_pmr_unsynchronized_pool_resource>,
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
        this: LvalueRef<Const<std_pmr_unsynchronized_pool_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<std_pmr_memory_resource> for std_pmr_unsynchronized_pool_resource {
    fn upcast(__p: Ptr<std_pmr_unsynchronized_pool_resource>) -> Ptr<std_pmr_memory_resource> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_pmr_unsynchronized_pool_resource> for std_pmr_memory_resource {
    fn downcast(__p: Ptr<std_pmr_memory_resource>) -> Ptr<std_pmr_unsynchronized_pool_resource> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_pmr_unsynchronized_pool_resource>(offset_of_field!(
                std_pmr_unsynchronized_pool_resource,
                __base
            ))
        })
    }
}
impl Polymorphic for std_pmr_unsynchronized_pool_resource {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_pmr_unsynchronized_pool_resource>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_pmr_unsynchronized_pool_resource {
    fn delete_virtual(__p: Ptr<std_pmr_unsynchronized_pool_resource>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_pmr_unsynchronized_pool_resource {
    fn destroy_virtual(this: LvalueRef<std_pmr_unsynchronized_pool_resource>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_pmr_unsynchronized_pool_resource {
    pub fn constructor_1(
        this: Ptr<Self>,
        options: LvalueRef<Const<std_pmr_pool_options>>,
        mut upstream: Ptr<std_pmr_memory_resource>,
    ) {
        let options = options.const_cast();
        std_pmr_memory_resource::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_pmr_unsynchronized_pool_resource::__VTABLE_0));
        field!(this, options_).write(options.read());
        field!(this, upstream_).write((upstream).clone());
        field!(this, pool_count_).write(0_usize);
        field!(this, pools_).write(
            (0..20)
                .map(|_| <std_pmr_unsynchronized_pool_resource_Pool>::default())
                .collect::<Box<[std_pmr_unsynchronized_pool_resource_Pool]>>(),
        );
        field!(this, large_).write(Ptr::<std_pmr_unsynchronized_pool_resource_Chunk>::null());
        let mut largest: usize = options.with(|__s| __s.largest_required_pool_block);
        if (largest == 0_usize) {
            largest = 4096_usize;
        }
        field!(this, pool_count_).write(1_usize);
        'loop_: while (this.with(|__s| __s.pool_count_) < (20 as usize))
            && (({
                std_pmr_unsynchronized_pool_resource::__block_size(
                    (this.with(|__s| __s.pool_count_)).wrapping_sub(1_usize),
                )
            }) < largest)
        {
            field!(this, pool_count_).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
        let __rhs = ({
            std_pmr_unsynchronized_pool_resource::__block_size(
                (this.with(|__s| __s.pool_count_)).wrapping_sub(1_usize),
            )
        });
        field!(field!(this, options_), largest_required_pool_block).write(__rhs);
        if (this.with(|__s| __s.options_.max_blocks_per_chunk) == 0_usize)
            || (this.with(|__s| __s.options_.max_blocks_per_chunk) > 1024_usize)
        {
            field!(field!(this, options_), max_blocks_per_chunk).write(1024_usize);
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (20 as usize)) {
                'for_body: {
                    ({
                        std_pmr_unsynchronized_pool_resource::__clear(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind(array_field_ptr!(this, pools_).offset((i) as isize)),
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
    pub fn constructor_2(this: Ptr<Self>) {
        {
            temporary!(__tmp_47: Value<std_pmr_pool_options > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_pmr_unsynchronized_pool_resource::constructor_1(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_47 = Rc::new(RefCell::new(<std_pmr_pool_options>::default()))
                )),
                ({ get_default_resource_85() }),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, mut upstream: Ptr<std_pmr_memory_resource>) {
        {
            temporary!(__tmp_48: Value<std_pmr_pool_options > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_pmr_unsynchronized_pool_resource::constructor_1(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_48 = Rc::new(RefCell::new(<std_pmr_pool_options>::default()))
                )),
                (upstream).clone(),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, options: LvalueRef<Const<std_pmr_pool_options>>) {
        let options = options.const_cast();
        std_pmr_unsynchronized_pool_resource::constructor_1(
            this.clone(),
            LvalueRef::bind((options).clone()),
            ({ get_default_resource_85() }),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.pool_count_)) {
                'for_body: {
                    'loop_: while !((array_elem!(this, pools_, i).with(|__s| __s.free.clone()))
                        .is_null())
                    {
                        let mut next: Ptr<std_pmr_unsynchronized_pool_resource_Free> =
                            array_elem!(this, pools_, i)
                                .with(|__s| __s.free.clone())
                                .with(|__s| __s.next.clone());
                        array_elem!(this, pools_, i)
                            .with(|__s| __s.free.clone())
                            .delete();
                        field!(array_elem!(this, pools_, i), free).write((next).clone());
                    }
                    ({
                        std_pmr_unsynchronized_pool_resource::__release(
                            LvalueRef::bind(this.clone()),
                            array_elem!(this, pools_, i).with(|__s| __s.chunks.clone()),
                        )
                    });
                    ({
                        std_pmr_unsynchronized_pool_resource::__clear(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind(array_field_ptr!(this, pools_).offset((i) as isize)),
                        )
                    });
                }
                i.prefix_inc();
            }
        }
        ({
            std_pmr_unsynchronized_pool_resource::__release(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.large_.clone()),
            )
        });
        field!(this, large_).write(Ptr::<std_pmr_unsynchronized_pool_resource_Chunk>::null());
    }
    pub fn upstream_resource(this: LvalueRef<Const<Self>>) -> Ptr<std_pmr_memory_resource> {
        let this = this.const_cast();
        return this.with(|__s| __s.upstream_.clone());
    }
    pub fn options(this: LvalueRef<Const<Self>>) -> std_pmr_pool_options {
        let this = this.const_cast();
        return this.with(|__s| __s.options_);
    }
    fn do_allocate(this: LvalueRef<Self>, mut bytes: usize, mut alignment: usize) -> AnyPtr {
        let this = this.as_pointer();
        let mut size: usize = if (bytes > alignment) {
            bytes
        } else {
            alignment
        };
        if (size > this.with(|__s| __s.options_.largest_required_pool_block)) {
            let mut memory: AnyPtr = ({
                std_pmr_memory_resource::allocate(
                    LvalueRef::bind(this.with(|__s| __s.upstream_.clone())),
                    bytes,
                    alignment,
                )
            });
            field!(this, large_).write(Ptr::alloc(std_pmr_unsynchronized_pool_resource_Chunk {
                next: this.with(|__s| __s.large_.clone()),
                memory: (memory).clone(),
                size: bytes,
                alignment: alignment,
            }));
            return memory;
        }
        let mut index: usize = ({ std_pmr_unsynchronized_pool_resource::__pool_of(size) });
        let pool: Ptr<std_pmr_unsynchronized_pool_resource_Pool> =
            array_field_ptr!(this, pools_).offset((index) as isize);
        if !((pool.with(|__s| __s.free.clone())).is_null()) {
            let mut free: Ptr<std_pmr_unsynchronized_pool_resource_Free> =
                pool.with(|__s| __s.free.clone());
            let mut memory: AnyPtr = free.with(|__s| __s.memory.clone());
            field!(pool, free).write(free.with(|__s| __s.next.clone()));
            free.delete();
            return memory;
        }
        let mut block_size: usize = ({ std_pmr_unsynchronized_pool_resource::__block_size(index) });
        if (pool.with(|__s| __s.left) == 0_usize) {
            let mut chunk_alignment: usize = (if (block_size < 16usize) {
                (16usize as u64)
            } else {
                (block_size as u64)
            } as usize);
            let mut chunk_size: usize = (block_size).wrapping_mul(pool.with(|__s| __s.next_count));
            let mut memory: AnyPtr = ({
                std_pmr_memory_resource::allocate(
                    LvalueRef::bind(this.with(|__s| __s.upstream_.clone())),
                    chunk_size,
                    chunk_alignment,
                )
            });
            field!(pool, chunks).write(Ptr::alloc(std_pmr_unsynchronized_pool_resource_Chunk {
                next: pool.with(|__s| __s.chunks.clone()),
                memory: (memory).clone(),
                size: chunk_size,
                alignment: chunk_alignment,
            }));
            field!(pool, position).write(memory.reinterpret_cast::<u8>());
            field!(pool, left).write(pool.with(|__s| __s.next_count));
            field!(pool, next_count)
                .write({ (pool.with(|__s| __s.next_count)).wrapping_mul(2_usize) });
            if ({ pool.with(|__s| __s.next_count) } > {
                this.with(|__s| __s.options_.max_blocks_per_chunk)
            }) {
                field!(pool, next_count).write(this.with(|__s| __s.options_.max_blocks_per_chunk));
            }
        }
        let mut memory: AnyPtr = (pool.with(|__s| __s.position.clone())).to_any();
        {
            let _ptr = field!(pool, position);
            _ptr.write(_ptr.read() + block_size)
        };
        field!(pool, left).with_mut(|__v| {
            __v.prefix_dec();
        });
        return memory;
    }
    fn do_deallocate(
        this: LvalueRef<Self>,
        mut memory: AnyPtr,
        mut bytes: usize,
        mut alignment: usize,
    ) {
        let this = this.as_pointer();
        let mut size: usize = if (bytes > alignment) {
            bytes
        } else {
            alignment
        };
        if (size <= this.with(|__s| __s.options_.largest_required_pool_block)) {
            let pool: Ptr<std_pmr_unsynchronized_pool_resource_Pool> =
                array_field_ptr!(this, pools_)
                    .offset(({ std_pmr_unsynchronized_pool_resource::__pool_of(size) }) as isize);
            field!(pool, free).write(Ptr::alloc(std_pmr_unsynchronized_pool_resource_Free {
                next: pool.with(|__s| __s.free.clone()),
                memory: (memory).clone(),
            }));
            return;
        }
        {
            let mut link: Ptr<Ptr<std_pmr_unsynchronized_pool_resource_Chunk>> =
                (field_ptr!(this, large_));
            'loop_: while !((link.read()).is_null()) {
                'for_body: {
                    if ({ (link.read()).with(|__s| __s.memory.clone()) } == { (memory).clone() }) {
                        let mut chunk: Ptr<std_pmr_unsynchronized_pool_resource_Chunk> =
                            (link.read());
                        link.write(chunk.with(|__s| __s.next.clone()));
                        chunk.delete();
                        ({
                            std_pmr_memory_resource::deallocate(
                                LvalueRef::bind(this.with(|__s| __s.upstream_.clone())),
                                (memory).clone(),
                                bytes,
                                alignment,
                            )
                        });
                        return;
                    }
                }
                link = (field_ptr!((link.read()), next));
            }
        }
    }
    fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ((field_ptr!(this, __base)) == (other));
    }
    fn __block_size(mut index: usize) -> usize {
        return (8_usize << index);
    }
    fn __pool_of(mut size: usize) -> usize {
        let mut index: usize = 0_usize;
        'loop_: while (({ std_pmr_unsynchronized_pool_resource::__block_size(index) }) < size) {
            index.prefix_inc();
        }
        return index;
    }
    fn __clear(this: LvalueRef<Self>, pool: LvalueRef<std_pmr_unsynchronized_pool_resource_Pool>) {
        let this = this.as_pointer();
        let pool = pool.as_pointer();
        field!(pool, chunks).write(Ptr::<std_pmr_unsynchronized_pool_resource_Chunk>::null());
        field!(pool, free).write(Ptr::<std_pmr_unsynchronized_pool_resource_Free>::null());
        field!(pool, position).write(Ptr::<u8>::null());
        field!(pool, left).write(0_usize);
        field!(pool, next_count).write(
            if (this.with(|__s| __s.options_.max_blocks_per_chunk) < 16_usize) {
                this.with(|__s| __s.options_.max_blocks_per_chunk)
            } else {
                16_usize
            },
        );
    }
    fn __release(
        this: LvalueRef<Self>,
        mut chunk: Ptr<std_pmr_unsynchronized_pool_resource_Chunk>,
    ) {
        let this = this.as_pointer();
        'loop_: while !((chunk).is_null()) {
            let mut next: Ptr<std_pmr_unsynchronized_pool_resource_Chunk> =
                chunk.with(|__s| __s.next.clone());
            ({
                std_pmr_memory_resource::deallocate(
                    LvalueRef::bind(this.with(|__s| __s.upstream_.clone())),
                    chunk.with(|__s| __s.memory.clone()),
                    chunk.with(|__s| __s.size),
                    chunk.with(|__s| __s.alignment),
                )
            });
            chunk.delete();
            chunk = (next).clone();
        }
    }
}
impl Destructible for std_pmr_unsynchronized_pool_resource {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_pmr_unsynchronized_pool_resource::__VTABLE_0));
        ({ std_pmr_unsynchronized_pool_resource::release(LvalueRef::bind(this.clone())) });
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(896)]
pub struct std_pmr_synchronized_pool_resource {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_pmr_memory_resource,
    #[offset(8)]
    #[byte_size(40)]
    mutex_: std_mutex,
    #[offset(48)]
    #[byte_size(848)]
    pools_: std_pmr_unsynchronized_pool_resource,
}
impl std_pmr_synchronized_pool_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable =
        std_pmr_memory_resource_VTable {
            __type: TypeInfo::of::<std_pmr_synchronized_pool_resource>(
                c"NSt3pmr26synchronized_pool_resourceE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std_pmr_synchronized_pool_resource>(
                    offset_of_field!(std_pmr_synchronized_pool_resource, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std_pmr_synchronized_pool_resource>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std_pmr_synchronized_pool_resource>(
                    offset_of_field!(std_pmr_synchronized_pool_resource, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std_pmr_synchronized_pool_resource>(
                    offset_of_field!(std_pmr_synchronized_pool_resource, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            do_allocate: |__this, __a0, __a1| {
                std_pmr_synchronized_pool_resource::do_allocate(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std_pmr_synchronized_pool_resource>(
                            offset_of_field!(std_pmr_synchronized_pool_resource, __base),
                        ),
                    ),
                    __a0,
                    __a1,
                )
            },
            do_deallocate: |__this, __a0, __a1, __a2| {
                std_pmr_synchronized_pool_resource::do_deallocate(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std_pmr_synchronized_pool_resource>(
                            offset_of_field!(std_pmr_synchronized_pool_resource, __base),
                        ),
                    ),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            do_is_equal: |__this, __a0| {
                std_pmr_synchronized_pool_resource::do_is_equal(
                    LvalueRef::bind(
                        (__this.const_cast()).derived_ptr::<std_pmr_synchronized_pool_resource>(
                            offset_of_field!(std_pmr_synchronized_pool_resource, __base),
                        ),
                    ),
                    __a0,
                )
            },
        };
    pub fn do_allocate_virtual(
        this: LvalueRef<std_pmr_synchronized_pool_resource>,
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
        this: LvalueRef<std_pmr_synchronized_pool_resource>,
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
        this: LvalueRef<Const<std_pmr_synchronized_pool_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<std_pmr_memory_resource> for std_pmr_synchronized_pool_resource {
    fn upcast(__p: Ptr<std_pmr_synchronized_pool_resource>) -> Ptr<std_pmr_memory_resource> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_pmr_synchronized_pool_resource> for std_pmr_memory_resource {
    fn downcast(__p: Ptr<std_pmr_memory_resource>) -> Ptr<std_pmr_synchronized_pool_resource> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_pmr_synchronized_pool_resource>(offset_of_field!(
                std_pmr_synchronized_pool_resource,
                __base
            ))
        })
    }
}
impl Polymorphic for std_pmr_synchronized_pool_resource {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_pmr_synchronized_pool_resource>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_pmr_synchronized_pool_resource {
    fn delete_virtual(__p: Ptr<std_pmr_synchronized_pool_resource>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_pmr_synchronized_pool_resource {
    fn destroy_virtual(this: LvalueRef<std_pmr_synchronized_pool_resource>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_pmr_synchronized_pool_resource {
    pub fn constructor_1(
        this: Ptr<Self>,
        options: LvalueRef<Const<std_pmr_pool_options>>,
        mut upstream: Ptr<std_pmr_memory_resource>,
    ) {
        let options = options.const_cast();
        std_pmr_memory_resource::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_pmr_synchronized_pool_resource::__VTABLE_0));
        std_mutex::constructor_1(field_ptr!(this, mutex_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, mutex_)));
            }
        });
        std_pmr_unsynchronized_pool_resource::constructor_1(
            field_ptr!(this, pools_),
            LvalueRef::bind((options).clone()),
            (upstream).clone(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, pools_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>) {
        {
            temporary!(__tmp_49: Value<std_pmr_pool_options > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_pmr_synchronized_pool_resource::constructor_1(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_49 = Rc::new(RefCell::new(<std_pmr_pool_options>::default()))
                )),
                ({ get_default_resource_85() }),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, mut upstream: Ptr<std_pmr_memory_resource>) {
        {
            temporary!(__tmp_50: Value<std_pmr_pool_options > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_pmr_synchronized_pool_resource::constructor_1(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_50 = Rc::new(RefCell::new(<std_pmr_pool_options>::default()))
                )),
                (upstream).clone(),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, options: LvalueRef<Const<std_pmr_pool_options>>) {
        let options = options.const_cast();
        std_pmr_synchronized_pool_resource::constructor_1(
            this.clone(),
            LvalueRef::bind((options).clone()),
            ({ get_default_resource_85() }),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        ({
            std_pmr_unsynchronized_pool_resource::release(LvalueRef::bind(field_ptr!(this, pools_)))
        });
    }
    pub fn upstream_resource(this: LvalueRef<Const<Self>>) -> Ptr<std_pmr_memory_resource> {
        let this = this.const_cast();
        return ({
            std_pmr_unsynchronized_pool_resource::upstream_resource(LvalueRef::bind(field_ptr!(
                this, pools_
            )))
        });
    }
    pub fn options(this: LvalueRef<Const<Self>>) -> std_pmr_pool_options {
        let this = this.const_cast();
        return ({
            std_pmr_unsynchronized_pool_resource::options(LvalueRef::bind(field_ptr!(this, pools_)))
        });
    }
    fn do_allocate(this: LvalueRef<Self>, mut bytes: usize, mut alignment: usize) -> AnyPtr {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        return ({
            std_pmr_memory_resource::allocate(
                LvalueRef::bind(field_ptr!(field_ptr!(this, pools_), __base)),
                bytes,
                alignment,
            )
        });
    }
    fn do_deallocate(
        this: LvalueRef<Self>,
        mut memory: AnyPtr,
        mut bytes: usize,
        mut alignment: usize,
    ) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        ({
            std_pmr_memory_resource::deallocate(
                LvalueRef::bind(field_ptr!(field_ptr!(this, pools_), __base)),
                (memory).clone(),
                bytes,
                alignment,
            )
        });
    }
    fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ((field_ptr!(this, __base)) == (other));
    }
}
impl Destructible for std_pmr_synchronized_pool_resource {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_pmr_synchronized_pool_resource::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, pools_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, mutex_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__ { #[offset(0)] #[byte_size(32)] pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_> for std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__ {  fn upcast(__p: Ptr< std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__ > ) -> Ptr< std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__> for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ > ) -> Ptr< std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__>(offset_of_field!(std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__, __base))) } }
impl std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_13(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<i32>>,
        __a1: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let __a0 = __a0.as_pointer();
        let __a1 = __a1.const_cast();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , LvalueRef::bind((__a1 ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ {}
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
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { pub  fn constructor_3_1(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args_2: RvalueRef<std___cpp2rust_mapped >, args_3: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = allocator.const_cast(); let args_2 = args_2.as_pointer(); let args_3 = args_3.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); ( { std___cpp2rust_using_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , { (*args_2.upgrade().deref())  } , RvalueRef ::bind ( (args_3 ).clone() ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { pub  fn constructor_3_2(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args: LvalueRef<(Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) >, ) { let allocator = allocator.const_cast(); let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); ( { std___cpp2rust_using_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::make_4_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____int ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { pub  fn constructor_3_3(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args: RvalueRef<(Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) >, ) { let allocator = allocator.const_cast(); let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); ( { std___cpp2rust_using_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::make_5_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____int ( field_ptr!(this, value) , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(64)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(48)]
    pub value: (
        Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
        Value<i32>,
    ),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ {  fn upcast(__p: Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > ) -> Ptr< std___cpp2rust_hash_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__> for std___cpp2rust_hash_link {  fn downcast(__p: Ptr< std___cpp2rust_hash_link > ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base))) } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); field!(this, code).write(_a0.with(|__s| __s . code ) ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); field!(this, code).write({ (*_a0.upgrade().deref()) . code  } ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
pub fn __cpp2rust_next_bucket_count_127(mut n: usize) -> usize {
    if (n < 14_usize) {
        return (({
            let __idx0 = (n) as usize;
            small_128.with(|rc| rc.borrow()[__idx0])
        }) as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_129.with(|rc| rc.borrow()[__idx0])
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
            primes_129.with(|rc| rc.borrow()[__idx0])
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ > { let this = this.as_pointer(); field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) > ; type Reference = LvalueRef<(Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___true_ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) >>; type IteratorCategory = ForwardIteratorTag ; }
pub fn operator_eq_130(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(64)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ { #[offset(0)] #[byte_size(8)] head_ : Ptr< std___cpp2rust_hash_link > , #[offset(8)] #[byte_size(8)] buckets_ : Ptr< Ptr< std___cpp2rust_hash_link > > , #[offset(16)] bucket_count_ : usize , #[offset(24)] size_ : usize , #[offset(32)] max_load_factor_ : f32 , #[offset(40)] next_resize_ : usize , #[offset(48)] #[byte_size(1)] hash_ : std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , #[offset(49)] #[byte_size(1)] equal_ : std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , #[offset(56)] #[byte_size(8)] allocator_ : std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ , }
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(allocator.read() ); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, ) { let allocator = allocator.const_cast(); { temporary!(__tmp_51: Value<std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_52: Value<std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::constructor_1(this.clone(), 0_usize , LvalueRef::bind(temporary!(__tmp_51 = Rc::new(RefCell::new(<std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_52 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >::default() ))) ), LvalueRef::bind((allocator ).clone() )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone())); } }); } pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(( { __cpp2rust_copied_57 ( LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(other.with(|__s| __s . allocator_ .clone()) ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_41 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_66 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_53: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_53 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_130 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_53.as_pointer() ) , ) } ) ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_127 ( n , ) } ) ;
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
} ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > , ) { let this = this.as_pointer(); let mut code : usize = ( { std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__find_88_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( found ).is_null() { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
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
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base))) , value) ) , ) } ) ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_33 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __find_88_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { __cpp2rust_copy_allocator_83 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_72 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_77 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} else { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
libcc2rs::shared_static!(
    static small_128: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
libcc2rs::shared_static!(
    static primes_129: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
#[byte_size(64)]
pub struct std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { #[offset(0)] #[byte_size(64)] pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_> for std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ {  fn upcast(__p: Ptr< std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ > ) -> Ptr< std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___> for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ > ) -> Ptr< std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___>(offset_of_field!(std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___, __base))) } }
impl std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { pub fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); let mut code : usize = ( { std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__find_88_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_54: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));node = ( { temporary!(__tmp_54 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_54.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) } ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , ) } ) ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_6(this: Ptr<Self>, __a0: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, ) { let __a0 = __a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::constructor_2(field_ptr!(this, __base), LvalueRef::bind((__a0 ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Counting {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_pmr_memory_resource,
    #[offset(8)]
    pub live: i32,
    #[offset(12)]
    pub total: i32,
    #[offset(16)]
    pub bytes: usize,
    #[offset(24)]
    #[byte_size(8)]
    pub up: Ptr<std_pmr_memory_resource>,
}
impl Counting {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<Counting>(c"8Counting"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Counting>(offset_of_field!(Counting, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Counting>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Counting>(offset_of_field!(Counting, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Counting>(offset_of_field!(Counting, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        do_allocate: |__this, __a0, __a1| {
            Counting::do_allocate(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<Counting>(offset_of_field!(Counting, __base)),
                ),
                __a0,
                __a1,
            )
        },
        do_deallocate: |__this, __a0, __a1, __a2| {
            Counting::do_deallocate(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<Counting>(offset_of_field!(Counting, __base)),
                ),
                __a0,
                __a1,
                __a2,
            )
        },
        do_is_equal: |__this, __a0| {
            Counting::do_is_equal(
                LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<Counting>(offset_of_field!(Counting, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn do_allocate_virtual(this: LvalueRef<Counting>, __a0: usize, __a1: usize) -> AnyPtr {
        std_pmr_memory_resource::do_allocate_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn do_deallocate_virtual(
        this: LvalueRef<Counting>,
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
        this: LvalueRef<Const<Counting>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<std_pmr_memory_resource> for Counting {
    fn upcast(__p: Ptr<Counting>) -> Ptr<std_pmr_memory_resource> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Counting> for std_pmr_memory_resource {
    fn downcast(__p: Ptr<std_pmr_memory_resource>) -> Ptr<Counting> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Counting>(offset_of_field!(Counting, __base)))
    }
}
impl Polymorphic for Counting {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Counting>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Counting {
    fn delete_virtual(__p: Ptr<Counting>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Counting {
    fn destroy_virtual(this: LvalueRef<Counting>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Counting {
    pub fn do_allocate(this: LvalueRef<Self>, mut n: usize, mut a: usize) -> AnyPtr {
        let this = this.as_pointer();
        field!(this, live).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, total).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, bytes).write({ (this.with(|__s| __s.bytes)).wrapping_add(n) });
        return ({
            std_pmr_memory_resource::allocate(
                LvalueRef::bind(this.with(|__s| __s.up.clone())),
                n,
                a,
            )
        });
    }
    pub fn do_deallocate(this: LvalueRef<Self>, mut p: AnyPtr, mut n: usize, mut a: usize) {
        let this = this.as_pointer();
        field!(this, live).with_mut(|__v| {
            __v.prefix_dec();
        });
        field!(this, bytes).write({ (this.with(|__s| __s.bytes)).wrapping_sub(n) });
        ({
            std_pmr_memory_resource::deallocate(
                LvalueRef::bind(this.with(|__s| __s.up.clone())),
                (p).clone(),
                n,
                a,
            )
        });
    }
    pub fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return ((field_ptr!(this, __base)) == (o));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Counting>>) {
        let _a0 = _a0.const_cast();
        std_pmr_memory_resource::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Counting::__VTABLE_0));
        field!(this, live).write(_a0.with(|__s| __s.live));
        field!(this, total).write(_a0.with(|__s| __s.total));
        field!(this, bytes).write(_a0.with(|__s| __s.bytes));
        field!(this, up).write(_a0.with(|__s| __s.up.clone()));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Counting>) {
        let _a0 = _a0.as_pointer();
        std_pmr_memory_resource::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Counting::__VTABLE_0));
        field!(this, live).write({ (*_a0.upgrade().deref()).live });
        field!(this, total).write({ (*_a0.upgrade().deref()).total });
        field!(this, bytes).write({ (*_a0.upgrade().deref()).bytes });
        field!(this, up).write({ (*_a0.upgrade().deref()).up.clone() });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_pmr_memory_resource::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Counting::__VTABLE_0));
        field!(this, live).write(0);
        field!(this, total).write(0);
        field!(this, bytes).write(0_usize);
        field!(this, up).write(({ new_delete_resource_103() }));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(c, Counting::constructor_1());
    {
        object!(
            v,
            (CxxVector<i32, std_pmr_polymorphic_allocator_int_>),
            |v| {
                temporary!(__tmp_55: Value<std_pmr_polymorphic_allocator_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::construct(
                    (v.clone()),
                    ((temporary!(
                        __tmp_55,
                        std_pmr_polymorphic_allocator_int_::constructor_2(
                            __tmp_55.as_pointer(),
                            (field_ptr!(c.as_pointer(), __base))
                        )
                    ))
                    .bind_lvalue_const(),),
                )
            }
        );
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while ((*i.borrow()) < 20) {
                'for_body: {
                    CxxVector::push_back(
                        (v.as_pointer()).bind_lvalue(),
                        (i.as_pointer()).bind_lvalue_const(),
                    );
                }
                (*i.borrow_mut()).postfix_inc();
            }
        }
        {
            temporary!(__tmp_61: Value<std_pmr_polymorphic_allocator_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                match (
                    {
                        {
                            {
                                {
                                    let mut __tmp_57 = { (((*v.borrow()).size()) as u64) };
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((__tmp_57)));
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                }
                            };
                            {
                                let mut __tmp_58 = { { (*c.borrow()).live } };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_58)));
                            }
                        };
                        {
                            let mut __tmp_59 = { ({ (*c.borrow()).total } > 0) };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_59)));
                            libcc2rs::cout()
                        }
                    },
                    {
                        (({
                            std_pmr_polymorphic_allocator_int_::resource(LvalueRef::bind(
                                temporary!(
                                    __tmp_61,
                                    Constructor::construct(
                                        (__tmp_61.as_pointer()),
                                        ((*v.borrow()).get_allocator(),)
                                    )
                                ),
                            ))
                        }) == (field_ptr!(c.as_pointer(), __base)))
                    },
                ) {
                    (__tmp_56, mut __tmp_60) => {
                        __tmp_56.with_mut(|__v: &mut Stream| __v.put((__tmp_60)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                }
            }
        };
        object!(
            w,
            (CxxVector<i32, std_pmr_polymorphic_allocator_int_>),
            |w| CxxVector::construct((w.clone()), ((v.as_pointer()).bind_lvalue_const(),))
        );
        {
            temporary!(__tmp_64: Value<std_pmr_polymorphic_allocator_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                match (
                    {
                        let mut __tmp_63 = {
                            (({
                                std_pmr_polymorphic_allocator_int_::resource(LvalueRef::bind(
                                    temporary!(
                                        __tmp_64,
                                        Constructor::construct(
                                            (__tmp_64.as_pointer()),
                                            ((*w.borrow()).get_allocator(),)
                                        )
                                    ),
                                ))
                            }) == ({ get_default_resource_85() }))
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_63)));
                        libcc2rs::cout()
                    },
                    { (({ (*w.borrow()).element((19_usize)) }).read()) },
                ) {
                    (__tmp_62, mut __tmp_65) => {
                        __tmp_62.with_mut(|__v: &mut Stream| __v.put((__tmp_65)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                }
            }
        };
        object!(
            s,
            (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__),
            |s| {
                temporary!(__tmp_66: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(s.clone(), Ptr::<i8 >::from_string_literal(b"a string that is long enough to be allocated" ) , LvalueRef::bind(temporary!(__tmp_66, std_pmr_polymorphic_allocator_char_::constructor_2(__tmp_66.as_pointer(), ( field_ptr!(c .as_pointer() , __base) ) ) ) ))
            }
        );
        match (
            match (
                ({
                    operator_shl_92(
                        LvalueRef::bind(libcc2rs::cout()),
                        LvalueRef::bind(s.as_pointer()),
                    )
                })
                .as_pointer(),
                { { (*c.borrow()).live } },
            ) {
                (__tmp_68, mut __tmp_69) => {
                    __tmp_68.with_mut(|__v: &mut Stream| __v.put((__tmp_69)));
                    (__tmp_68).clone()
                }
            },
        ) {
            (__tmp_67,) => {
                __tmp_67.with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
        object!(l, (std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ), |l| { temporary!(__tmp_70: Value<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_2(l.clone(), LvalueRef::bind(temporary!(__tmp_70, std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_2(__tmp_70.as_pointer(), ( field_ptr!(c .as_pointer() , __base) ) ) ) ))  });
        ({
            std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::emplace_back_46_const_char__ref_arr47arr ( LvalueRef::bind(l .as_pointer() ) , Ptr::<i8 >::from_string_literal(b"another string that is long enough to allocate" ) , )
        });
        ({
            std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::push_back_44 ( LvalueRef::bind(l .as_pointer() ) , LvalueRef ::bind ( s .as_pointer() ) , )
        });
        {
            temporary!(__tmp_74: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_77: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_78: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                match (
                    match (
                        {
                            let mut __tmp_73 = {
                                ({
                                    std_pmr_memory_resource::is_equal(
                                        LvalueRef::bind(
                                            ({
                                                std_pmr_polymorphic_allocator_char_::resource(
                                                    LvalueRef::bind(temporary!(
                                                        __tmp_74 = Rc::new(RefCell::new(
                                                            ({
                                                                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind((( { std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::front_36 ( LvalueRef::bind(l .as_pointer() ) , ) } ) ).as_pointer() ) , )
                                                            })
                                                        ))
                                                    )),
                                                )
                                            }),
                                        ),
                                        LvalueRef::bind(field_ptr!(c.as_pointer(), __base)),
                                    )
                                })
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_73)));
                            libcc2rs::cout()
                        },
                        {
                            (({
                                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::size ( LvalueRef::bind((( { std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::back_38 ( LvalueRef::bind(l .as_pointer() ) , ) } ) ).as_pointer() ) , )
                            }) as u64)
                        },
                    ) {
                        (__tmp_72, mut __tmp_75) => {
                            __tmp_72.with_mut(|__v: &mut Stream| __v.put((__tmp_75)));
                            (__tmp_72).clone()
                        }
                    },
                    {
                        ({
                            temporary!(
                                __tmp_77 = Rc::new(RefCell::new(
                                    ({
                                        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind((( { std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::back_38 ( LvalueRef::bind(l .as_pointer() ) , ) } ) ).as_pointer() ) , )
                                    })
                                ))
                            );
                            temporary!(
                                __tmp_78 = Rc::new(RefCell::new(
                                    ({
                                        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind(s .as_pointer() ) , )
                                    })
                                ))
                            );
                            operator_eq_59(
                                LvalueRef::bind(__tmp_77.as_pointer()),
                                LvalueRef::bind(__tmp_78.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_71, mut __tmp_76) => {
                        __tmp_71.with_mut(|__v: &mut Stream| __v.put((__tmp_76)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                }
            }
        };
        object!(m, (std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ), |m| { temporary!(__tmp_79: Value<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_7(m.clone(), LvalueRef::bind(temporary!(__tmp_79, std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_2(__tmp_79.as_pointer(), ( field_ptr!(c .as_pointer() , __base) ) ) ) ))  });
        {
            temporary!(__tmp_80: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ :: operator_assign_19 ( LvalueRef::bind((( { temporary!(__tmp_80 = Rc::new(RefCell::new(1 ))); std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_80.as_pointer() ) , ) } ) ).as_pointer() ) , Ptr::<i8 >::from_string_literal(b"one" ) , )
        };
        {
            temporary!(__tmp_81: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_81 = Rc::new(RefCell::new(2)));
                    std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::emplace_7_int_const_char__ref_arr4arr_0 ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_81.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"two" ) , )
                });
            }
        };
        {
            temporary!(__tmp_82: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_82 = Rc::new(RefCell::new(3)));
                    std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::try_emplace_9_const_char__ref_arr6arr ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_82.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"three" ) , )
                });
            }
        };
        {
            temporary!(__tmp_84: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_86: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_85: Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_83: Value<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_83,
                        ({
                            temporary!(__tmp_84 = Rc::new(RefCell::new(4)));
                            temporary!(__tmp_85, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__tmp_85.as_pointer(), Ptr::<i8 >::from_string_literal(b"four" ) , LvalueRef::bind(temporary!(__tmp_86 = Rc::new(RefCell::new(<std_pmr_polymorphic_allocator_char_ >::default() ))) )) );
                            pair_construct_131(
                                __tmp_83.as_pointer(),
                                RvalueRef::bind(__tmp_84.as_pointer()),
                                RvalueRef::bind(__tmp_85.as_pointer()),
                            )
                        })
                    );
                    std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::insert_38 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_83.as_pointer() ) , )
                });
            }
        };
        {
            let __begin1 : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) )) ;
            let __end1 : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::end_21 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) )) ;
            'loop_: while !({
                operator_eq_122(
                    LvalueRef::bind(__begin1.as_pointer()),
                    LvalueRef::bind(__end1.as_pointer()),
                )
            }) {
                'for_body: {
                    let __decomp_132 : Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > = (( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).as_pointer() ;
                    let k: Ptr<i32> = ({
                        (*__decomp_132.upgrade().deref())
                            .get_value::<0>()
                            .as_pointer()
                    });
                    let x : Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > = ({ ((*__decomp_132.upgrade().deref()) ).get_value::<1>().as_pointer() }) ;
                    {
                        temporary!(__tmp_90: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        match (
                            ({
                                operator_shl_92(
                                    LvalueRef::bind({
                                        let mut __tmp_88 = { (k.read()) };
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put((__tmp_88)));
                                        libcc2rs::cout()
                                    }),
                                    LvalueRef::bind((x).clone()),
                                )
                            })
                            .as_pointer(),
                            {
                                (({
                                    std_pmr_polymorphic_allocator_char_::resource(LvalueRef::bind(
                                        temporary!(
                                            __tmp_90 = Rc::new(RefCell::new(
                                                ({
                                                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind((x ).clone()) , )
                                                })
                                            ))
                                        ),
                                    ))
                                }) == (field_ptr!(c.as_pointer(), __base)))
                            },
                        ) {
                            (__tmp_87, mut __tmp_89) => {
                                __tmp_87.with_mut(|__v: &mut Stream| __v.put((__tmp_89)));
                            }
                        }
                    };
                }
                std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
            }
        }
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        };
        object!(u, (std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ), |u| { temporary!(__tmp_91: Value<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::constructor_6(u.clone(), LvalueRef::bind(temporary!(__tmp_91, std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::constructor_2(__tmp_91.as_pointer(), ( field_ptr!(c .as_pointer() , __base) ) ) ) ))  });
        {
            temporary!(__tmp_93: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_92: Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( { temporary!(__tmp_92, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__tmp_92.as_pointer(), Ptr::<i8 >::from_string_literal(b"x" ) , LvalueRef::bind(temporary!(__tmp_93 = Rc::new(RefCell::new(<std_pmr_polymorphic_allocator_char_ >::default() ))) )) ); std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ :: operator_index_3 ( LvalueRef::bind(u .as_pointer() ) , RvalueRef ::bind ( __tmp_92.as_pointer() ) , ) } ) ).as_pointer() .write( 5 )
        };
        {
            temporary!(__tmp_95: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_94: Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( { temporary!(__tmp_94, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__tmp_94.as_pointer(), Ptr::<i8 >::from_string_literal(b"x" ) , LvalueRef::bind(temporary!(__tmp_95 = Rc::new(RefCell::new(<std_pmr_polymorphic_allocator_char_ >::default() ))) )) ); std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ :: operator_index_3 ( LvalueRef::bind(u .as_pointer() ) , RvalueRef ::bind ( __tmp_94.as_pointer() ) , ) } ) ).as_pointer() .with_mut(|__v| { __v. prefix_inc (); })
        };
        {
            temporary!(__tmp_100: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_99: Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_104: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_103: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                match (
                    match (
                        {
                            let mut __tmp_98 = {
                                ((( { temporary!(__tmp_99, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__tmp_99.as_pointer(), Ptr::<i8 >::from_string_literal(b"x" ) , LvalueRef::bind(temporary!(__tmp_100 = Rc::new(RefCell::new(<std_pmr_polymorphic_allocator_char_ >::default() ))) )) ); std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ :: operator_index_3 ( LvalueRef::bind(u .as_pointer() ) , RvalueRef ::bind ( __tmp_99.as_pointer() ) , ) } ) ).as_pointer().read())
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_98)));
                            libcc2rs::cout()
                        },
                        {
                            (({
                                std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::size ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
                            }) as u64)
                        },
                    ) {
                        (__tmp_97, mut __tmp_101) => {
                            __tmp_97.with_mut(|__v: &mut Stream| __v.put((__tmp_101)));
                            (__tmp_97).clone()
                        }
                    },
                    {
                        ({
                            std_pmr_memory_resource::is_equal(
                                LvalueRef::bind(
                                    ({
                                        std_pmr_polymorphic_allocator_char_::resource(
                                            LvalueRef::bind(temporary!(
                                                __tmp_103 = Rc::new(RefCell::new(
                                                    ({
                                                        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind({ (( * ( { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_104 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::begin_21 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).0 .as_pointer()  }) , )
                                                    })
                                                ))
                                            )),
                                        )
                                    }),
                                ),
                                LvalueRef::bind(field_ptr!(c.as_pointer(), __base)),
                            )
                        })
                    },
                ) {
                    (__tmp_96, mut __tmp_102) => {
                        __tmp_96.with_mut(|__v: &mut Stream| __v.put((__tmp_102)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                }
            }
        };
        object!(
            d,
            (std_deque_int__std_pmr_polymorphic_allocator_int__),
            |d| {
                temporary!(__tmp_106: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
                temporary!(__tmp_105: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_107: Value<std_pmr_polymorphic_allocator_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_deque_int__std_pmr_polymorphic_allocator_int__::constructor_6(
                    d.clone(),
                    ParameterObject::bind(temporary!(
                        __tmp_105 = Rc::new(RefCell::new(CxxInitializerList::new(
                            (temporary!(
                                __tmp_106 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))
                            )
                            .decay()),
                            3
                        )))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_107,
                        std_pmr_polymorphic_allocator_int_::constructor_2(
                            __tmp_107.as_pointer(),
                            (field_ptr!(c.as_pointer(), __base))
                        )
                    )),
                )
            }
        );
        {
            temporary!(__tmp_108: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_108 = Rc::new(RefCell::new(0)));
                std_deque_int__std_pmr_polymorphic_allocator_int__::push_front_49(
                    LvalueRef::bind(d.as_pointer()),
                    RvalueRef::bind(__tmp_108.as_pointer()),
                )
            })
        };
        {
            match (
                {
                    let mut __tmp_110 = {
                        (({
                            std_deque_int__std_pmr_polymorphic_allocator_int__::size(
                                LvalueRef::bind(d.as_pointer()),
                            )
                        }) as u64)
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_110)));
                    libcc2rs::cout()
                },
                {
                    (({
                        std_deque_int__std_pmr_polymorphic_allocator_int__::operator_index_37(
                            LvalueRef::bind(d.as_pointer()),
                            3_usize,
                        )
                    })
                    .as_pointer()
                    .read())
                },
            ) {
                (__tmp_109, mut __tmp_111) => {
                    __tmp_109.with_mut(|__v: &mut Stream| __v.put((__tmp_111)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
        object!(
            t,
            (std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__),
            |t| {
                temporary!(__tmp_113: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
                temporary!(__tmp_112: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_114: Value<std_pmr_polymorphic_allocator_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__::constructor_13(
                    t.clone(),
                    ParameterObject::bind(temporary!(
                        __tmp_112 = Rc::new(RefCell::new(CxxInitializerList::new(
                            (temporary!(
                                __tmp_113 = Rc::new(RefCell::new(Box::<[_]>::from([3, 1, 2,])))
                            )
                            .decay()),
                            3
                        )))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_114,
                        std_pmr_polymorphic_allocator_int_::constructor_2(
                            __tmp_114.as_pointer(),
                            (field_ptr!(c.as_pointer(), __base))
                        )
                    )),
                )
            }
        );
        {
            temporary!(__tmp_117: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                match (
                    {
                        let mut __tmp_116 = {
                            ((( { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_117 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::begin_18 ( LvalueRef::bind(field_ptr!(t .as_pointer() , __base) ) , ) } ) )))) , ) } ) ).const_cast().read())
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_116)));
                        libcc2rs::cout()
                    },
                    {
                        (({
                            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::size ( LvalueRef::bind(field_ptr!(t .as_pointer() , __base) ) , )
                        }) as u64)
                    },
                ) {
                    (__tmp_115, mut __tmp_118) => {
                        __tmp_115.with_mut(|__v: &mut Stream| __v.put((__tmp_118)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                }
            }
        };
        object!(
            f,
            (std_forward_list_int__std_pmr_polymorphic_allocator_int__),
            |f| {
                temporary!(__tmp_120: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
                temporary!(__tmp_119: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_121: Value<std_pmr_polymorphic_allocator_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_forward_list_int__std_pmr_polymorphic_allocator_int__::constructor_6(
                    f.clone(),
                    ParameterObject::bind(temporary!(
                        __tmp_119 = Rc::new(RefCell::new(CxxInitializerList::new(
                            (temporary!(
                                __tmp_120 = Rc::new(RefCell::new(Box::<[_]>::from([3, 1,])))
                            )
                            .decay()),
                            2
                        )))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_121,
                        std_pmr_polymorphic_allocator_int_::constructor_2(
                            __tmp_121.as_pointer(),
                            (field_ptr!(c.as_pointer(), __base))
                        )
                    )),
                )
            }
        );
        {
            {
                let mut __tmp_122 = {
                    (({
                        std_forward_list_int__std_pmr_polymorphic_allocator_int__::front_30(
                            LvalueRef::bind(f.as_pointer()),
                        )
                    })
                    .as_pointer()
                    .read())
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_122)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
        object!(mut vs, (CxxVector<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___> ), |vs| { temporary!(__tmp_123: Value<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::construct((vs), ((temporary!(__tmp_123, std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_2(__tmp_123.as_pointer(), ( field_ptr!(c .as_pointer() , __base) ) ) )).bind_lvalue_const(),))  });
        CxxVector::emplace_back(
            (&mut vs),
            (Ptr::<i8>::from_string_literal(
                b"in a vector, a string that is long",
            ),),
        );
        {
            temporary!(__tmp_125: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_124: Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back((&mut vs ), (temporary!(__tmp_124, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__tmp_124.as_pointer(), Ptr::<i8 >::from_string_literal(b"x" ) , LvalueRef::bind(temporary!(__tmp_125 = Rc::new(RefCell::new(<std_pmr_polymorphic_allocator_char_ >::default() ))) )) )).bind_rvalue())
        };
        {
            temporary!(__tmp_129: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_131: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match ((( { operator_shl_92 ( LvalueRef ::bind ( match ({ let mut __tmp_128 = { ( ( ( { std_pmr_polymorphic_allocator_char_::resource ( LvalueRef::bind(temporary!(__tmp_129 = Rc::new(RefCell::new(( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind((vs ).element((0_usize )) ) , ) } ) )))) , ) } ) == ( field_ptr!(c .as_pointer() , __base) ) ) )  }; libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_128 )));libcc2rs::cout()  } , { ( ( ( { std_pmr_polymorphic_allocator_char_::resource ( LvalueRef::bind(temporary!(__tmp_131 = Rc::new(RefCell::new(( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind((vs ).element((1_usize )) ) , ) } ) )))) , ) } ) == ( field_ptr!(c .as_pointer() , __base) ) ) )  },) { (__tmp_127, mut __tmp_130,) => { {__tmp_127.with_mut(|__v: &mut Stream| __v.put((__tmp_130 )));(__tmp_127 ).clone()} } } ) , LvalueRef ::bind ( (vs ).element((0_usize )) ) , ) } ) ).as_pointer() ,) { (__tmp_126,) => { {__tmp_126.with_mut(|__v: &mut Stream| __v.put((( '\n' as i8 ) )));} } }
        };
        object!(
            l1,
            (std_list_int__std_pmr_polymorphic_allocator_int__),
            |l1| {
                temporary!(__tmp_133: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
                temporary!(__tmp_132: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_134: Value<std_pmr_polymorphic_allocator_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_list_int__std_pmr_polymorphic_allocator_int__::constructor_6(
                    l1.clone(),
                    ParameterObject::bind(temporary!(
                        __tmp_132 = Rc::new(RefCell::new(CxxInitializerList::new(
                            (temporary!(
                                __tmp_133 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))
                            )
                            .decay()),
                            2
                        )))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_134,
                        std_pmr_polymorphic_allocator_int_::constructor_2(
                            __tmp_134.as_pointer(),
                            (field_ptr!(c.as_pointer(), __base))
                        )
                    )),
                )
            }
        );
        object!(
            l2,
            (std_list_int__std_pmr_polymorphic_allocator_int__),
            |l2| {
                temporary!(__tmp_136: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
                temporary!(__tmp_135: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_137: Value<std_pmr_polymorphic_allocator_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_list_int__std_pmr_polymorphic_allocator_int__::constructor_6(
                    l2.clone(),
                    ParameterObject::bind(temporary!(
                        __tmp_135 = Rc::new(RefCell::new(CxxInitializerList::new(
                            (temporary!(__tmp_136 = Rc::new(RefCell::new(Box::<[_]>::from([3,]))))
                                .decay()),
                            1
                        )))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_137 =
                            Rc::new(RefCell::new(<std_pmr_polymorphic_allocator_int_>::default()))
                    )),
                )
            }
        );
        assign!(l2 = RvalueRef(l1));
        {
            temporary!(__tmp_141: Value<std_pmr_polymorphic_allocator_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                match (
                    {
                        let mut __tmp_139 = {
                            (({
                                std_list_int__std_pmr_polymorphic_allocator_int__::size(
                                    LvalueRef::bind(l2.as_pointer()),
                                )
                            }) as u64)
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_139)));
                        libcc2rs::cout()
                    },
                    {
                        (({
                            std_pmr_polymorphic_allocator_int_::resource(LvalueRef::bind(
                                temporary!(
                                    __tmp_141 = Rc::new(RefCell::new(
                                        ({
                                            std_list_int__std_pmr_polymorphic_allocator_int__::get_allocator ( LvalueRef::bind(l2 .as_pointer() ) , )
                                        })
                                    ))
                                ),
                            ))
                        }) == (field_ptr!(c.as_pointer(), __base)))
                    },
                ) {
                    (__tmp_138, mut __tmp_140) => {
                        __tmp_138.with_mut(|__v: &mut Stream| __v.put((__tmp_140)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                }
            }
        };
    }
    {
        {
            {
                let mut __tmp_142 = { { (*c.borrow()).live } };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_142)));
            };
            {
                let mut __tmp_143 = { ({ (*c.borrow()).bytes } as u64) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_143)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let buf: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..512).map(|_| 0_i8).collect::<Box<[i8]>>()));
    object!(
        mono,
        std_pmr_monotonic_buffer_resource::constructor_3(
            (buf.decay()).to_any(),
            ::std::mem::size_of::<[i8; 512]>(),
            ({ null_memory_resource_105() })
        )
    );
    {
        object!(
            v,
            (CxxVector<i32, std_pmr_polymorphic_allocator_int_>),
            |v| {
                temporary!(__tmp_144: Value<std_pmr_polymorphic_allocator_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::construct(
                    (v.clone()),
                    ((temporary!(
                        __tmp_144,
                        std_pmr_polymorphic_allocator_int_::constructor_2(
                            __tmp_144.as_pointer(),
                            (field_ptr!(mono.as_pointer(), __base))
                        )
                    ))
                    .bind_lvalue_const(),),
                )
            }
        );
        {
            let mut i: i32 = 0;
            'loop_: while (i < 10) {
                'for_body: {
                    CxxVector::push_back(
                        (v.as_pointer()).bind_lvalue(),
                        ((Rc::new(RefCell::new((i * i)))).as_pointer()).bind_rvalue(),
                    );
                }
                i.postfix_inc();
            }
        }
        {
            {
                let mut __tmp_145 = { (({ (*v.borrow()).element((9_usize)) }).read()) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_145)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
        match ::libcc2rs::catch::<()>(&["St9bad_alloc"], || {
            ({ throwing_vector_reserve_133(LvalueRef::bind(v.as_pointer()), 1000_usize) });
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<std_bad_alloc>>("St9bad_alloc") {
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"bad\n")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    };
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
    }
    {
        object!(
            m2,
            std_pmr_monotonic_buffer_resource::constructor_1((field_ptr!(c.as_pointer(), __base)))
        );
        object!(
            l,
            (std_list_int__std_pmr_polymorphic_allocator_int__),
            |l| {
                temporary!(__tmp_146: Value<std_pmr_polymorphic_allocator_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_list_int__std_pmr_polymorphic_allocator_int__::constructor_2(
                    l.clone(),
                    LvalueRef::bind(temporary!(
                        __tmp_146,
                        std_pmr_polymorphic_allocator_int_::constructor_2(
                            __tmp_146.as_pointer(),
                            (field_ptr!(m2.as_pointer(), __base))
                        )
                    )),
                )
            }
        );
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while ((*i.borrow()) < 100) {
                'for_body: {
                    ({
                        std_list_int__std_pmr_polymorphic_allocator_int__::push_back_44(
                            LvalueRef::bind(l.as_pointer()),
                            LvalueRef::bind(i.as_pointer()),
                        )
                    });
                }
                (*i.borrow_mut()).postfix_inc();
            }
        }
        {
            {
                {
                    let mut __tmp_147 = {
                        (({
                            std_list_int__std_pmr_polymorphic_allocator_int__::size(
                                LvalueRef::bind(l.as_pointer()),
                            )
                        }) as u64)
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_147)));
                };
                {
                    let mut __tmp_148 = { ({ (*c.borrow()).live } > 0) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_148)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
    }
    {
        {
            let mut __tmp_149 = { { (*c.borrow()).live } };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_149)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        object!(
            pool,
            std_pmr_unsynchronized_pool_resource::constructor_3(
                (field_ptr!(c.as_pointer(), __base))
            )
        );
        let mut p: AnyPtr = ({
            std_pmr_memory_resource::allocate(
                LvalueRef::bind(field_ptr!(pool.as_pointer(), __base)),
                24_usize,
                16usize,
            )
        });
        let mut q: AnyPtr = ({
            std_pmr_memory_resource::allocate(
                LvalueRef::bind(field_ptr!(pool.as_pointer(), __base)),
                10000_usize,
                16usize,
            )
        });
        object!(m, (std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ ), |m| { temporary!(__tmp_150: Value<std_pmr_polymorphic_allocator_std_pair_const_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___::constructor_7(m.clone(), LvalueRef::bind(temporary!(__tmp_150, std_pmr_polymorphic_allocator_std_pair_const_int__int__::constructor_2(__tmp_150.as_pointer(), ( field_ptr!(pool .as_pointer() , __base) ) ) ) ))  });
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while ((*i.borrow()) < 100) {
                'for_body: {
                    let __rhs = (*i.borrow());
                    (( { std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( i .as_pointer() ) , ) } ) ).as_pointer() .write( __rhs ) ;
                }
                (*i.borrow_mut()).postfix_inc();
            }
        }
        ({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
        });
        ({
            std_pmr_memory_resource::deallocate(
                LvalueRef::bind(field_ptr!(pool.as_pointer(), __base)),
                (p).clone(),
                24_usize,
                16usize,
            )
        });
        ({
            std_pmr_memory_resource::deallocate(
                LvalueRef::bind(field_ptr!(pool.as_pointer(), __base)),
                (q).clone(),
                10000_usize,
                16usize,
            )
        });
        {
            {
                let mut __tmp_151 = { ({ (*c.borrow()).live } > 0) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_151)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
        ({ std_pmr_unsynchronized_pool_resource::release(LvalueRef::bind(pool.as_pointer())) });
        {
            {
                let mut __tmp_152 = { { (*c.borrow()).live } };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_152)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
    }
    {
        object!(pool, std_pmr_synchronized_pool_resource::constructor_2());
        object!(
            a,
            std_pmr_polymorphic_allocator_int_::constructor_2(
                (field_ptr!(pool.as_pointer(), __base))
            )
        );
        let mut p: Ptr<i32> = ({
            std_pmr_polymorphic_allocator_int_::allocate(LvalueRef::bind(a.as_pointer()), 3_usize)
        });
        {
            temporary!(__tmp_153: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_153 = Rc::new(RefCell::new(7)));
                std_pmr_polymorphic_allocator_int_::construct_14_int_int(
                    LvalueRef::bind(a.as_pointer()),
                    (p).clone(),
                    RvalueRef::bind(__tmp_153.as_pointer()),
                )
            })
        };
        {
            {
                let mut __tmp_154 = { (p.read()) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_154)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
        ({
            std_pmr_polymorphic_allocator_int_::deallocate(
                LvalueRef::bind(a.as_pointer()),
                (p).clone(),
                3_usize,
            )
        });
    }
    let mut old: Ptr<std_pmr_memory_resource> =
        ({ set_default_resource_109((field_ptr!(c.as_pointer(), __base))) });
    {
        object!(
            mut v,
            (CxxVector<i8, std_pmr_polymorphic_allocator_char_>),
            |v| CxxVector::construct((v), ((100_usize),))
        );
        {
            {
                let mut __tmp_155 = { { (*c.borrow()).live } };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_155)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
    }
    ({ set_default_resource_109((old).clone()) });
    {
        {
            let mut __tmp_156 = { { (*c.borrow()).live } };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_156)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}pub fn allocator_traits_allocate_1 ( allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, mut size : usize , ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >{
    let allocator = allocator.as_pointer();
    return ({
        std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::allocate ( LvalueRef::bind((allocator ).clone()) , size , )
    });
}pub fn allocator_traits_allocate_3 ( allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >, mut size : usize , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >{
    let allocator = allocator.as_pointer();
    return ({
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::allocate ( LvalueRef::bind((allocator ).clone()) , size , )
    });
}pub fn allocator_traits_allocate_5 ( allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >, mut size : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >{
    let allocator = allocator.as_pointer();
    return ({
        std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::allocate ( LvalueRef::bind((allocator ).clone()) , size , )
    });
}
pub fn allocator_traits_allocate_7(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_int_>,
    mut size: usize,
) -> Ptr<i32> {
    let allocator = allocator.as_pointer();
    return ({
        std_pmr_polymorphic_allocator_int_::allocate(LvalueRef::bind((allocator).clone()), size)
    });
}
pub fn allocator_traits_allocate_9(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__>,
    mut size: usize,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.as_pointer();
    return ({
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__::allocate(
            LvalueRef::bind((allocator).clone()),
            size,
        )
    });
}
pub fn allocator_traits_allocate_11(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__>,
    mut size: usize,
) -> Ptr<std___cpp2rust_forward_node_int_> {
    let allocator = allocator.as_pointer();
    return ({
        std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__::allocate(
            LvalueRef::bind((allocator).clone()),
            size,
        )
    });
}
pub fn allocator_traits_allocate_13(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__>,
    mut size: usize,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.as_pointer();
    return ({
        std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__::allocate(
            LvalueRef::bind((allocator).clone()),
            size,
        )
    });
}
pub fn allocator_traits_allocate_15(
    allocator: LvalueRef<
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___,
    >,
    mut size: usize,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.as_pointer();
    return ({
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___::allocate(
            LvalueRef::bind((allocator).clone()),
            size,
        )
    });
}
pub fn allocator_traits_allocate_96(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut size: usize,
) -> Ptr<i8> {
    let allocator = allocator.as_pointer();
    return ({
        std_pmr_polymorphic_allocator_char_::allocate(LvalueRef::bind((allocator).clone()), size)
    });
}
pub fn allocator_traits_deallocate_2(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
    mut pointer : Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::deallocate ( LvalueRef::bind((allocator ).clone()) , (pointer ).clone() , size , )
    });
}
pub fn allocator_traits_deallocate_4(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >,
    mut pointer : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::deallocate ( LvalueRef::bind((allocator ).clone()) , (pointer ).clone() , size , )
    });
}
pub fn allocator_traits_deallocate_6(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >,
    mut pointer : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::deallocate ( LvalueRef::bind((allocator ).clone()) , (pointer ).clone() , size , )
    });
}
pub fn allocator_traits_deallocate_8(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_int_>,
    mut pointer: Ptr<i32>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_int_::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    });
}
pub fn allocator_traits_deallocate_10(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__>,
    mut pointer: Ptr<std___cpp2rust_tree_node_int_>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    });
}
pub fn allocator_traits_deallocate_12(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__>,
    mut pointer: Ptr<std___cpp2rust_forward_node_int_>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    });
}
pub fn allocator_traits_deallocate_14(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__>,
    mut pointer: Ptr<std___cpp2rust_list_node_int_>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    });
}
pub fn allocator_traits_deallocate_16(
    allocator: LvalueRef<
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___,
    >,
    mut pointer: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___::deallocate ( LvalueRef::bind((allocator ).clone()) , (pointer ).clone() , size , )
    });
}
pub fn allocator_traits_deallocate_98(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut pointer: Ptr<i8>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_char_::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    });
}
pub fn __allocator_construct_134(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut object: Ptr<i8>,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_char_::construct_14_char(
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    });
}
pub fn allocator_traits_construct_97(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut object: Ptr<i8>,
) {
    let allocator = allocator.as_pointer();
    ({ __allocator_construct_134(0, LvalueRef::bind((allocator).clone()), (object).clone()) });
}
pub fn __allocator_destroy_135(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
    mut object : Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::destroy_15_struct_std___cpp2rust_list_node_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( LvalueRef::bind((allocator ).clone()) , (object ).clone() , )
    });
}
pub fn __allocator_destroy_136(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::destroy_15_struct_std___cpp2rust_tree_node_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_______ ( LvalueRef::bind((allocator ).clone()) , (object ).clone() , )
    });
}
pub fn __allocator_destroy_137(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >,
    mut object : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::destroy_15_struct_std___cpp2rust_hash_node_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int___ ( LvalueRef::bind((allocator ).clone()) , (object ).clone() , )
    });
}
pub fn __allocator_destroy_138(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_int_>,
    mut object: Ptr<i32>,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_int_::destroy_15_int(
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    });
}
pub fn __allocator_destroy_139(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__>,
    mut object: Ptr<std___cpp2rust_tree_node_int_>,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__::destroy_15_struct_std___cpp2rust_tree_node_int_ ( LvalueRef::bind((allocator ).clone()) , (object ).clone() , )
    });
}
pub fn __allocator_destroy_140(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__>,
    mut object: Ptr<std___cpp2rust_forward_node_int_>,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__::destroy_15_struct_std___cpp2rust_forward_node_int_ ( LvalueRef::bind((allocator ).clone()) , (object ).clone() , )
    });
}
pub fn __allocator_destroy_141(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__::destroy_15_struct_std___cpp2rust_list_node_int_ ( LvalueRef::bind((allocator ).clone()) , (object ).clone() , )
    });
}
pub fn __allocator_destroy_142(
    mut _a0: i32,
    allocator: LvalueRef<
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___,
    >,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.as_pointer();
    ({
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___::destroy_15_struct_std___cpp2rust_tree_node_struct_std_pair_const_int__int___ ( LvalueRef::bind((allocator ).clone()) , (object ).clone() , )
    });
}
pub fn allocator_traits_destroy_38(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
    mut object : Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
) {
    let allocator = allocator.as_pointer();
    ({ __allocator_destroy_135(0, LvalueRef::bind((allocator).clone()), (object).clone()) });
}
pub fn allocator_traits_destroy_40(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) {
    let allocator = allocator.as_pointer();
    ({ __allocator_destroy_136(0, LvalueRef::bind((allocator).clone()), (object).clone()) });
}
pub fn allocator_traits_destroy_42(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >,
    mut object : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >,
) {
    let allocator = allocator.as_pointer();
    ({ __allocator_destroy_137(0, LvalueRef::bind((allocator).clone()), (object).clone()) });
}
pub fn allocator_traits_destroy_44(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_int_>,
    mut object: Ptr<i32>,
) {
    let allocator = allocator.as_pointer();
    ({ __allocator_destroy_138(0, LvalueRef::bind((allocator).clone()), (object).clone()) });
}
pub fn allocator_traits_destroy_46(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__>,
    mut object: Ptr<std___cpp2rust_tree_node_int_>,
) {
    let allocator = allocator.as_pointer();
    ({ __allocator_destroy_139(0, LvalueRef::bind((allocator).clone()), (object).clone()) });
}
pub fn allocator_traits_destroy_48(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__>,
    mut object: Ptr<std___cpp2rust_forward_node_int_>,
) {
    let allocator = allocator.as_pointer();
    ({ __allocator_destroy_140(0, LvalueRef::bind((allocator).clone()), (object).clone()) });
}
pub fn allocator_traits_destroy_50(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
) {
    let allocator = allocator.as_pointer();
    ({ __allocator_destroy_141(0, LvalueRef::bind((allocator).clone()), (object).clone()) });
}
pub fn allocator_traits_destroy_52(
    allocator: LvalueRef<
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___,
    >,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.as_pointer();
    ({ __allocator_destroy_142(0, LvalueRef::bind((allocator).clone()), (object).clone()) });
}
pub fn throwing___throw_length_error_99(mut what: Ptr<i8>) {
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
pub fn throwing___throw_out_of_range_95(mut what: Ptr<i8>) {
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
pub fn pair_construct_131(
    __return: Ptr<(
        Value<i32>,
        Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    )>,
    first: RvalueRef<i32>,
    second: RvalueRef<
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
    >,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write((first.read()));
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_4((__return.clone()).with(|__p| __p.1.as_pointer()), RvalueRef::bind((second ).clone() )) ;
    };
    return;
}
pub fn char_traits_eq_94(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ((a.read()) as i32) } == { ((b.read()) as i32) });
}
pub fn char_traits_lt_87(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ (((a.read()) as u8) as i32) } < { (((b.read()) as u8) as i32) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn throwing_vector_reserve_133(
    self_: LvalueRef<CxxVector<i32, std_pmr_polymorphic_allocator_int_>>,
    mut n: usize,
) {
    let self_ = self_.as_pointer();
    if ({ n } > { (*self_.upgrade().deref()).max_size() }) {
        ({ throwing___throw_length_error_99(Ptr::<i8>::from_string_literal(b"vector::reserve")) });
    }
    CxxVector::reserve(((self_).clone()).bind_lvalue(), (n));
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , (Ptr< i8 > ,), OrphanRuleMarker> for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ { fn emplace_construct ( a: LvalueRef<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, p: Ptr< Self > , __args: (Ptr< i8 > ,) ) { let (args,) = __args; let a = a.as_pointer(); & ( ( { std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::construct_14_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____const_char__ref_arr35arr ( LvalueRef::bind((a ).clone()) , (p ).clone() , (args ).clone() , ) } ) ) ;
} }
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
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i8>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        __return
            .write(({ Self::select_on_container_copy_construction(LvalueRef::bind((a).clone())) }));
    }
}
impl Cpp17Allocator for std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { type ValueType = (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) ; type DifferenceType = isize ; type SizeType = usize ; type PropagateOnContainerCopyAssignment = FalseType ; type PropagateOnContainerMoveAssignment = FalseType ; type PropagateOnContainerSwap = FalseType ; type IsAlwaysEqual = FalseType ; fn allocate ( a: LvalueRef<Self >, n: usize , ) -> Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > { let a = a.as_pointer(); ( { Self::allocate ( LvalueRef::bind((a ).clone()) , n , ) } ) } fn deallocate ( a: LvalueRef<Self >, p: Ptr< (Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > , n: usize , ) { let a = a.as_pointer(); & ( ( { Self::deallocate ( LvalueRef::bind((a ).clone()) , (p ).clone() , n , ) } ) ) ;
} fn select_on_container_copy_construction ( __return: Ptr< Self > , a: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); __return .write ( ( { Self::select_on_container_copy_construction ( LvalueRef::bind((a ).clone()) , ) } ) ) ;
} }
impl Cpp17Allocator for std_pmr_polymorphic_allocator_std_pair_const_int__int__ {
    type ValueType = (Value<i32>, Value<i32>);
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<(Value<i32>, Value<i32>)> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<(Value<i32>, Value<i32>)>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        __return
            .write(({ Self::select_on_container_copy_construction(LvalueRef::bind((a).clone())) }));
    }
}
impl Cpp17Allocator for std_pmr_polymorphic_allocator_int_ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<i32> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i32>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        __return
            .write(({ Self::select_on_container_copy_construction(LvalueRef::bind((a).clone())) }));
    }
}
impl Cpp17Allocator for std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { type ValueType = (Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) ; type DifferenceType = isize ; type SizeType = usize ; type PropagateOnContainerCopyAssignment = FalseType ; type PropagateOnContainerMoveAssignment = FalseType ; type PropagateOnContainerSwap = FalseType ; type IsAlwaysEqual = FalseType ; fn allocate ( a: LvalueRef<Self >, n: usize , ) -> Ptr< (Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) > { let a = a.as_pointer(); ( { Self::allocate ( LvalueRef::bind((a ).clone()) , n , ) } ) } fn deallocate ( a: LvalueRef<Self >, p: Ptr< (Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) > , n: usize , ) { let a = a.as_pointer(); & ( ( { Self::deallocate ( LvalueRef::bind((a ).clone()) , (p ).clone() , n , ) } ) ) ;
} fn select_on_container_copy_construction ( __return: Ptr< Self > , a: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); __return .write ( ( { Self::select_on_container_copy_construction ( LvalueRef::bind((a ).clone()) , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { type IndirectionResult = LvalueRef<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<i32>, Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { type IndirectionResult = LvalueRef<(Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>, Value<i32>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_int__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_forward_iterator_int__false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_forward_iterator_int__false_ {
    type IndirectionResult = LvalueRef<i32>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_forward_iterator_int__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_forward_iterator_int__false_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Cpp17AllocatorDestroy<i32> for std_pmr_polymorphic_allocator_int_ {
    fn destroy(a: LvalueRef<Self>, p: Ptr<i32>) {
        let a = a.as_pointer();
        &({ Self::destroy_15_int(LvalueRef::bind((a).clone()), (p).clone()) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(__return.clone(), LvalueRef::bind((args ).clone() )) ;
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_4(__return.clone(), RvalueRef::bind((args ).clone() )) ;
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)>
    for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(__return.clone(), LvalueRef::bind((args ).clone() )) ;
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
impl Constructor<(LvalueRef<Const<Self>>,)> for std_pmr_polymorphic_allocator_int_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Cpp17AllocatorConstruct<i32, (LvalueRef<Const<i32>>,)> for std_pmr_polymorphic_allocator_int_ {
    fn construct(a: LvalueRef<Self>, p: Ptr<i32>, __args: (LvalueRef<Const<i32>>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.const_cast();
        &({
            Self::construct_14_int_const_int_ref(
                LvalueRef::bind((a).clone()),
                (p).clone(),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (LvalueRef<Const<i32>>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.const_cast();
        __return.write((args.read()));
    }
}
impl Cpp17AllocatorDestroy<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > for std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { fn destroy ( a: LvalueRef<Self >, p: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , ) { let a = a.as_pointer(); & ( ( { Self::destroy_15_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( LvalueRef::bind((a ).clone()) , (p ).clone() , ) } ) ) ;
} }
impl Cpp17Allocator for std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { type ValueType = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ; type DifferenceType = isize ; type SizeType = usize ; type PropagateOnContainerCopyAssignment = FalseType ; type PropagateOnContainerMoveAssignment = FalseType ; type PropagateOnContainerSwap = FalseType ; type IsAlwaysEqual = FalseType ; fn allocate ( a: LvalueRef<Self >, n: usize , ) -> Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > { let a = a.as_pointer(); ( { Self::allocate ( LvalueRef::bind((a ).clone()) , n , ) } ) } fn deallocate ( a: LvalueRef<Self >, p: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , n: usize , ) { let a = a.as_pointer(); & ( ( { Self::deallocate ( LvalueRef::bind((a ).clone()) , (p ).clone() , n , ) } ) ) ;
} fn select_on_container_copy_construction ( __return: Ptr< Self > , a: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); __return .write ( ( { Self::select_on_container_copy_construction ( LvalueRef::bind((a ).clone()) , ) } ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Cpp17AllocatorConstruct<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , (RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >,)> for std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { fn construct ( a: LvalueRef<Self >, p: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , __args: (RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >,) ) { let (args,) = __args; let a = a.as_pointer(); let args = args.as_pointer(); & ( ( { Self::construct_14_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( LvalueRef::bind((a ).clone()) , (p ).clone() , RvalueRef ::bind ( (args ).clone() ) , ) } ) ) ;
} fn construct_at ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , a: LvalueRef<Self >, __args: (RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >,) ) { let (args,) = __args; let a = a.as_pointer(); let args = args.as_pointer(); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_4(__return.clone(), RvalueRef::bind((args ).clone() )) ;
} }
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)> for std_pmr_polymorphic_allocator_int_ {
    fn construct(a: LvalueRef<Self>, p: Ptr<i32>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            Self::construct_14_int_int(
                LvalueRef::bind((a).clone()),
                (p).clone(),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write((args.read()));
    }
}
impl Cpp17AllocatorDestroy<i8> for std_pmr_polymorphic_allocator_char_ {
    fn destroy(a: LvalueRef<Self>, p: Ptr<i8>) {
        let a = a.as_pointer();
        &({ Self::destroy_15_char(LvalueRef::bind((a).clone()), (p).clone()) });
    }
}
impl Cpp17AllocatorConstruct<i8, ()> for std_pmr_polymorphic_allocator_char_ {
    fn construct(a: LvalueRef<Self>, p: Ptr<i8>, __args: ()) {
        let () = __args;
        let a = a.as_pointer();
        &({ Self::construct_14_char(LvalueRef::bind((a).clone()), (p).clone()) });
    }
    fn construct_at(__return: Ptr<i8>, a: LvalueRef<Self>, __args: ()) {
        let () = __args;
        let a = a.as_pointer();
        __return.write(0_i8);
    }
}
impl Constructor<()> for std_pmr_polymorphic_allocator_char_ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_pmr_polymorphic_allocator_char_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_pmr_polymorphic_allocator_std_pair_const_int__int__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_forward_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_pmr_polymorphic_allocator_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_pmr_polymorphic_allocator_char_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_pmr_polymorphic_allocator_std_pair_const_int__int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_forward_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_deque_int__std_pmr_polymorphic_allocator_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_int__std_pmr_polymorphic_allocator_int__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_deque_int__std_pmr_polymorphic_allocator_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_int__std_pmr_polymorphic_allocator_int__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_forward_list_int__std_pmr_polymorphic_allocator_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_forward_list_int__std_pmr_polymorphic_allocator_int__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_forward_list_int__std_pmr_polymorphic_allocator_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_forward_list_int__std_pmr_polymorphic_allocator_int__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_list_int__std_pmr_polymorphic_allocator_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_int__std_pmr_polymorphic_allocator_int__::copy_assign is never defined"
        )
    }
}
impl CopyAssignable for std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::copy_assign is never defined") } }
impl MoveAssignable for std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = allocator_arg_0.with(|_| ());
    let _ = npos_90.with(|_| ());
    let _ = memory_order_seq_cst_100.with(|_| ());
    let _ = __max_pools_126.with(|_| ());
}
