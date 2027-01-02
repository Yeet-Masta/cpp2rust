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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { type DifferenceType = i64 ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { type DifferenceType = i64 ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
pub fn __invoke_0(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() }).call()
        };
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return libcc2rs::is_lt({
            StrongOrdering::from(
                (*a.upgrade().deref()).compare_chars((*b.upgrade().deref()).chars()),
            )
        });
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_function_call {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_function_call {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_function_call>(c"St17bad_function_call"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_function_call>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_function_call::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_function_call>(offset_of_field!(
                    std_bad_function_call,
                    __base
                )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_function_call>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_function_call {
    fn delete_virtual(__p: Ptr<std_bad_function_call>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_function_call {
    fn destroy_virtual(this: LvalueRef<std_bad_function_call>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_function_call {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"bad_function_call");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_function_call>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_function_call>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
}
impl std_function_int__int__ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, callable_).write({
            std_function_int__int__::make_17_class__lambda_at_coroutine_expressions_cpp_91_32_(
                RvalueRef::bind((f).clone()),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_int__int__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_int__int_>,
}
impl std_function_int__int__ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = this.const_cast();
        if (field!(this, callable_).cloned()).is_null() {
            {
                throwing___throw_bad_function_call_1()
            };
        }
        return {
            std___cpp2rust_callable_base_int__int_::call_virtual(
                LvalueRef::bind(field!(this, callable_).cloned()),
                args,
            )
        };
    }
    fn make_17_class__lambda_at_coroutine_expressions_cpp_91_32_(
        f: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_int__int__ {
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
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_int__int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_int__int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_int__int_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_int__int_>, i32) -> i32,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__int_>(
                c"St24__cpp2rust_callable_baseIiJiEE",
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
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>, __a0: i32) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_int__int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_,
            >(c"St19__cpp2rust_callableIZ5exprsvE3$_0iJiEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_>() { return Some(Box::new(__p.clone())); }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_, __base))), __a0,)
            },
            clone: |__this| {
                std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_,
        >,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_>,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_pointer();
        {
            return { ({ ((*this.upgrade().deref()).f_).clone() }).call(args) };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_2(Ptr::<i8>::from_string_literal(b"Z5exprsvE3$_0")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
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
pub struct std___cpp2rust_indices__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple__ {}
impl std_tuple__ {
    pub fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}pub fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_2_1(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_4 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_5 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_6(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >,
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
pub fn __cpp2rust_copied_7(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_8(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_9(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_10(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_11(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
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
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub fn key ( value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> LvalueRef<Const<Vec<i8> >> { let value = value.const_cast(); return LvalueRef ::bind ( ( *value.upgrade().deref()  ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_6 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_void_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_void_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: AnyPtr) {
        field!(this, address_).write(AnyPtr::default());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        mut _a0: AnyPtr,
    ) -> LvalueRef<std_coroutine_handle_void_> {
        let this = this.as_pointer();
        field!(this, address_).write(AnyPtr::default());
        return LvalueRef::bind((this).clone());
    }
    pub fn address(this: LvalueRef<Const<Self>>) -> AnyPtr {
        let this = this.const_cast();
        return field!(this, address_).cloned();
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_void_ {
        let mut result: std_coroutine_handle_void_ = <std_coroutine_handle_void_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, address_).cloned()).is_null());
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return libcc2rs::coroutine::done(field!(this, address_).cloned());
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume(field!(this, address_).cloned());
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume(field!(this, address_).cloned());
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy(field!(this, address_).cloned());
    }
}
impl Default for std_coroutine_handle_void_ {
    fn default() -> Self {
        {
            std_coroutine_handle_void_ {
                address_: AnyPtr::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_Job_promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Job_promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_Job_promise_type_ {
        let mut result: std_coroutine_handle_Job_promise_type_ =
            <std_coroutine_handle_Job_promise_type_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return { std_coroutine_handle_void_::from_address(field!(this, address_).cloned()) };
    }
}
impl Default for std_coroutine_handle_Job_promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_Job_promise_type_ {
                address_: AnyPtr::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_suspend_never {}
impl std_suspend_never {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn await_suspend(this: LvalueRef<Const<Self>>, mut _a0: std_coroutine_handle_void_) {
        let this = this.const_cast();
    }
    pub fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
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
                LvalueRef::bind(({ generic_category_13() }).const_cast()),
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
                category_: (({ generic_category_13() }).const_cast()),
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
                LvalueRef::bind(({ system_category_14() }).const_cast()),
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
                category_: (({ system_category_14() }).const_cast()),
            }
        }
    }
}
pub fn operator_eq_15(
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
            temporary!(__tmp_0: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new({
                        std_error_category::default_error_condition_virtual(
                            LvalueRef::bind(this.clone()),
                            code,
                        )
                    }))
                );
                operator_eq_15(
                    LvalueRef::bind(__tmp_0.as_pointer()),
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
                    LvalueRef::bind(({ generic_category_13() }).const_cast()),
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
pub fn generic_category_13() -> LvalueRef<Const<std_error_category>> {
    let _ = category_16.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_16.with(|v| v.as_pointer()), __base));
}
pub fn system_category_14() -> LvalueRef<Const<std_error_category>> {
    let _ = category_17.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_17.with(|v| v.as_pointer()), __base));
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
            temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(__tmp_1, {
                    std_error_code::message(
                        LvalueRef::bind(code.as_pointer()),
                        __tmp_1.as_pointer(),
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
            temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_2 = Rc::new(RefCell::new({
                        let mut __s = {
                            let mut r = { (*what.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        };
                        __s.append_chars(
                            (*temporary!(__tmp_3, {
                                std_error_code::message(
                                    LvalueRef::bind(code.as_pointer()),
                                    __tmp_3.as_pointer(),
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
            temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_4 = Rc::new(RefCell::new({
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
            temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                    __tmp_5 = Rc::new(RefCell::new({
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
libcc2rs::shared_static!(
    static category_16: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_16.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    static category_17: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_17.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( field_ptr!(this, value) , (((args ).clone()).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); move_keyed_pair( field_ptr!(this, value) , ((args ).clone()).bind_rvalue()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<i8> >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32 ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<i32>),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base .clone() } ); move_keyed_pair( field_ptr!(this, value) , (field_ptr!(_a0 , value) ).bind_rvalue()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
pub fn __cpp2rust_tree_next_18(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((field!(link, right).cloned()).is_null()) {
        link = field!(link, right).cloned();
        'loop_: while !((field!(link, left).cloned()).is_null()) {
            link = field!(link, left).cloned();
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, right).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return if { field!(link, right).cloned() } != { (parent).clone() } {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_19(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (field!(link, red).read())
        && (((field!(link, parent).cloned()).is_null())
            || ({ field!(field!(link, parent).cloned(), parent).cloned() } == { (link).clone() }))
    {
        return field!(link, right).cloned();
    }
    if !((field!(link, left).cloned()).is_null()) {
        link = field!(link, left).cloned();
        'loop_: while !((field!(link, right).cloned()).is_null()) {
            link = field!(link, right).cloned();
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, left).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_20(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(from, parent).cloned();
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((to).clone());
    } else if { (from).clone() } == { field!(parent, left).cloned() } {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_21(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_20((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_22(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_20((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_23(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if { (parent).clone() } == { field!(header, left).cloned() } {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if { (parent).clone() } == { field!(header, right).cloned() } {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { field!(header, parent).cloned() })
        && (field!(field!(link, parent).cloned(), red).read())
    {
        parent = field!(link, parent).cloned();
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = field!(parent, parent).cloned();
        let mut parent_left: bool = { (parent).clone() } == { field!(grandparent, left).cloned() };
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            field!(grandparent, right).cloned()
        } else {
            field!(grandparent, left).cloned()
        };
        if (!((uncle).is_null())) && (field!(uncle, red).read()) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if { (link).clone() } == { field!(parent, right).cloned() } {
                {
                    __cpp2rust_tree_rotate_left_21((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_22((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_22((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_21((header).clone(), (grandparent).clone())
            };
        }
    }
    field!(field!(header, parent).cloned(), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value)   ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > { let this = this.as_pointer(); let __rhs =   { __cpp2rust_tree_next_18 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
let __rhs =   { __cpp2rust_tree_next_18 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(field!(other, __link_).cloned() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_eq_24(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<i32>)>,
}
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_7 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_6: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_6 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_24 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_6.as_pointer() ) , ) }   ) } { 'for_body: { { temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_19 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_23 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_8: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_8,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_8.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_map_std_basic_string_char___int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ , }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_10: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_9: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(( *( *temporary!(__tmp_10,   { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::try_emplace_11 ( LvalueRef::bind(this.clone()) , __tmp_10.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_11 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer();   { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::__try_emplace_18_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} fn __try_emplace_18_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_11: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_11 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_11.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_std___cpp2rust_thread_main_ {}
impl std_default_delete_std___cpp2rust_thread_main_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<std___cpp2rust_thread_main>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(8usize > 0_usize, "sizeof(T) > 0");;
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
pub struct std_default_delete_V_ {}
impl std_default_delete_V_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<V>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(8usize > 0_usize, "sizeof(T) > 0");;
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
pub struct std_default_delete_W_ {}
impl std_default_delete_W_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<W>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(8usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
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
pub struct std_default_delete_int_ {}
impl std_default_delete_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<std___cpp2rust_thread_main>,
}
impl std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ { pub  fn constructor_2(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_thread_main > , ) { field!(this, pointer_).write((p ).clone() ); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_thread_main > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std___cpp2rust_thread_main_ > = Rc::new(RefCell::new(<std_default_delete_std___cpp2rust_thread_main_ >::default() )) ;
;
;
std_default_delete_std___cpp2rust_thread_main_ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_W_ptr__std_default_delete_W___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<W>,
}
impl std___unique_ptr_data_W_ptr__std_default_delete_W___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<W>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<W>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_W_> =
            Rc::new(RefCell::new(<std_default_delete_W_>::default()));
        std_default_delete_W_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std___unique_ptr_data_V_ptr__std_default_delete_V___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<V>,
        _a1: LvalueRef<std___unique_ptr_data_W_ptr__std_default_delete_W___true_>,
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
pub struct std___unique_ptr_data_V_ptr__std_default_delete_V___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<V>,
}
impl std___unique_ptr_data_V_ptr__std_default_delete_V___true_ {
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<V>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_V_> =
            Rc::new(RefCell::new(<std_default_delete_V_>::default()));
        std_default_delete_V_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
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
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let mut old: Ptr<i32> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: Ptr::<i32>::null(),
            }
        }
    }
}
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_thread_main>) {
        std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ , }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_thread_main> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_thread_main> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std___cpp2rust_thread_main> {
        let this = this.as_pointer();
        let mut p: Ptr<std___cpp2rust_thread_main> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<std___cpp2rust_thread_main>::null());
        return p;
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<std___cpp2rust_thread_main>::null());
    }
}
impl std_unique_ptr_V__std_default_delete_V__ {
    pub fn constructor_7_1(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_W__std_default_delete_W__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_V_ptr__std_default_delete_V___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_W__std_default_delete_W__::release(LvalueRef::bind((other).clone()))
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_V__std_default_delete_V__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_V_ptr__std_default_delete_V___true_,
}
impl std_unique_ptr_V__std_default_delete_V__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<V> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
}
impl Destructible for std_unique_ptr_V__std_default_delete_V__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_V_ptr__std_default_delete_V___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<V>::null());
    }
}
impl std_unique_ptr_W__std_default_delete_W__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<W>) {
        std___unique_ptr_data_W_ptr__std_default_delete_W___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_W__std_default_delete_W__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_W_ptr__std_default_delete_W___true_,
}
impl std_unique_ptr_W__std_default_delete_W__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<W> {
        let this = this.as_pointer();
        let mut p: Ptr<W> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<W>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_W__std_default_delete_W__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_W_ptr__std_default_delete_W___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<W>::null());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn construct_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_int__std_default_delete_int__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn make_unique_25(__return: Ptr<std_unique_ptr_W__std_default_delete_W__>) {
    std_unique_ptr_W__std_default_delete_W__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<W as ZeroInitialization>::zero_init());
        W::constructor_1(__p.clone());
        __p
    });
    return;
}
pub fn make_unique_26(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
        __return.clone(),
        Ptr::alloc(args.read()),
    );
    return;
}
impl std_shared_ptr_Loc_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Loc_27>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write({ std_shared_ptr_Loc_::__new_block_40_struct_Loc((p).clone(), FalseType) });
        {
            std_shared_ptr_Loc_::__share_this_44_struct_Loc(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_Loc_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Loc_27>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_Loc_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_Loc_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_12(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_Loc_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<Loc_27>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_Loc_>) {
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
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Loc_27> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    fn __new_block_40_struct_Loc(mut p: Ptr<Loc_27>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(8usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___pointer_block_Loc_ as ZeroInitialization>::zero_init());
                    std___pointer_block_Loc_::constructor_1(__p.clone(), (p).clone());
                    __p
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            );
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
    fn __share_43_struct_Loc_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Loc_27>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_struct_Loc(this: LvalueRef<Self>, mut p: Ptr<Loc_27>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_Loc_::__share_43_struct_Loc_struct_std_integral_constant__Bool__false_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0_i64,
            )
        };
    }
}
impl Destructible for std_shared_ptr_Loc_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_Loc_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_Loc_>>,
    ) -> LvalueRef<std_shared_ptr_Loc_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_12: Value<std_shared_ptr_Loc_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_Loc_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_12,
                        std_shared_ptr_Loc_::constructor_10(
                            __tmp_12.as_pointer(),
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
impl MoveAssignable for std_shared_ptr_Loc_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_Loc_>,
    ) -> LvalueRef<std_shared_ptr_Loc_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_13: Value<std_shared_ptr_Loc_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_Loc_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_13,
                        std_shared_ptr_Loc_::constructor_12(
                            __tmp_13.as_pointer(),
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
impl Default for std_shared_ptr_Loc_ {
    fn default() -> Self {
        {
            std_shared_ptr_Loc_ {
                pointer_: Ptr::<Loc_27>::null(),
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
pub struct std___pointer_block_Loc_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<Loc_27>,
}
impl std___pointer_block_Loc_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Loc_>(c"St15__pointer_blockIZ5exprsvE3LocE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_Loc_>(offset_of_field!(
                std___pointer_block_Loc_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Loc_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_Loc_>(offset_of_field!(
                std___pointer_block_Loc_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_Loc_>(offset_of_field!(
                std___pointer_block_Loc_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_Loc_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_Loc_>(offset_of_field!(
                    std___pointer_block_Loc_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_Loc_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_Loc_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_Loc_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Loc_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_Loc_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Loc_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Loc_27>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Loc_::__VTABLE_0));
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
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_Loc_>>) {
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
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Loc_::__VTABLE_0));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_Loc_>) {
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
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Loc_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_Loc_ {}
pub fn make_shared_28(
    __return: Ptr<std_shared_ptr_Loc_>,
    args_0: RvalueRef<i32>,
    args_1: RvalueRef<i32>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let mut p: Ptr<Loc_27> = {
        let __p = Ptr::alloc(<Loc_27 as ZeroInitialization>::zero_init());
        Loc_27::constructor_1(__p.clone(), args_0.read(), args_1.read());
        __p
    };
    std_shared_ptr_Loc_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn __cpp2rust_check_thread_29(mut error: i32) {
    if error != 0 {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_system_error as ZeroInitialization>::zero_init());
                std_system_error::constructor_4(
                    __p.clone(),
                    error,
                    LvalueRef::bind(({ generic_category_13() }).const_cast()),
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
        {
            __cpp2rust_check_thread_29(libcc2rs::c_pthread_mutex_lock(field_ptr!(this, mutex_)))
        };
    }
    pub fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return libcc2rs::c_pthread_mutex_trylock(field_ptr!(this, mutex_)) == 0;
    }
    pub fn unlock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_unlock(field_ptr!(this, mutex_));
    }
    pub fn native_handle(this: LvalueRef<Self>) -> Ptr<PthreadMutex> {
        let this = this.as_pointer();
        return field_ptr!(this, mutex_);
    }
}
impl Destructible for std_mutex {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_destroy(field_ptr!(this, mutex_));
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
        {
            std_mutex::lock(LvalueRef::bind((field!(this, mutex_).cloned()).clone()))
        };
    }
}
impl Destructible for std_lock_guard_std_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std_mutex::unlock(LvalueRef::bind((field!(this, mutex_).cloned()).clone()))
        };
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_thread_main {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_thread_main_VTable>,
}
pub struct std___cpp2rust_thread_main_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___cpp2rust_thread_main>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_thread_main>),
    pub __destroy: fn(Ptr<std___cpp2rust_thread_main>),
    pub run: fn(LvalueRef<std___cpp2rust_thread_main>),
}
impl std___cpp2rust_thread_main {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_main>(c"St22__cpp2rust_thread_main"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        run: |__this| pure_virtual_call(),
    };
    pub fn run_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().run;
        __f(this)
    }
}
impl std___cpp2rust_thread_main {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_main>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_thread_main>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
}
impl std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
        field!(this, args_).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(24)]
pub struct std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn()>,
    #[offset(16)]
    #[byte_size(1)]
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>(c"St22__cpp2rust_thread_callIZN8OnThread13await_suspendESt16coroutine_handleIvEEUlvE_JEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__, __base)); __p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, |  { std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>(offset_of_field!(std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__, __base))), ) },};
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__::call_3(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices__>::default(),
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
        field!(this, args_).write(field!(_a0, args_).read());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_ });
    }
    fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_pointer();
        {
            __invoke_0(RvalueRef::bind(field_ptr!(this, f_)))
        };
    }
}
pub fn __cpp2rust_run_thread_30(mut main: AnyPtr) -> AnyPtr {
    object!(owner, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(main .reinterpret_cast::<std___cpp2rust_thread_main>() ));
    {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ :: operator_arrow ( LvalueRef::bind(owner .as_pointer() ) , )
        }))
    };
    return AnyPtr::default();
}
impl std_thread {
    pub fn constructor_2_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        {
            __cpp2rust_check_thread_29 ( libcc2rs::c_pthread_create(   field_ptr!(field_ptr!(this , id_) , thread_)    ,  Ptr::<PthreadAttr>::null()  ,  FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_30)  ,  (  { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) }   ).to_any()  ) , )
        };
        {
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        };
    }
}
pub fn operator_eq_31(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return a.thread_ == b.thread_;
}
pub fn operator_cmp_32(mut a: std_thread_id, mut b: std_thread_id) -> libcc2rs::StrongOrdering {
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a.thread_), &(b.thread_)));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_thread_id {
    #[offset(0)]
    thread_: u64,
}
impl std_thread_id {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut thread: u64) {
        field!(this, thread_).write(thread);
    }
}
impl Default for std_thread_id {
    fn default() -> Self {
        { std_thread_id { thread_: 0_u64 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_thread {
    #[offset(0)]
    #[byte_size(8)]
    id_: std_thread_id,
}
impl std_thread {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_thread>) {
        let other = other.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        {
            std_thread::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_thread>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, id_)).bind_lvalue(),
            (field_ptr!(other, id_)).bind_lvalue(),
        );
    }
    pub fn joinable(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({ operator_eq_31(field!(this, id_).read(), <std_thread_id>::default()) });
    }
    pub fn join(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            __cpp2rust_check_thread_29(if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
                libcc2rs::c_pthread_join(
                    field!(field!(this, id_), thread_).read(),
                    Ptr::<AnyPtr>::null(),
                )
            } else {
                libc::EINVAL
            })
        };
        let __rhs = <std_thread_id>::default();
        field!(this, id_).write(__rhs);
    }
    pub fn detach(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            __cpp2rust_check_thread_29(if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
                libcc2rs::c_pthread_detach(field!(field!(this, id_), thread_).read())
            } else {
                libc::EINVAL
            })
        };
        let __rhs = <std_thread_id>::default();
        field!(this, id_).write(__rhs);
    }
    pub fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = this.const_cast();
        return field!(this, id_).read();
    }
    pub fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        return field!(field!(this, id_), thread_).read();
    }
    pub fn hardware_concurrency() -> u32 {
        return (libcc2rs::c_sysconf((84_u32) as i32)) as u32;
    }
}
impl Destructible for std_thread {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
            libcc2rs::terminate();
        }
    }
}
impl MoveAssignable for std_thread {
    fn move_assign(this: LvalueRef<Self>, other: RvalueRef<std_thread>) -> LvalueRef<std_thread> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
            libcc2rs::terminate();
        }
        ({
            std_thread::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_thread {
    fn default() -> Self {
        {
            std_thread {
                id_: <std_thread_id>::default(),
            }
        }
    }
}
libcc2rs::shared_static!(
    pub static ready_33: Value<CxxVector<std_coroutine_handle_void_>> = {
        let __static: Value<CxxVector<std_coroutine_handle_void_>> = Rc::new(RefCell::new({
            let __v: Value<CxxVector<std_coroutine_handle_void_>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CxxVector::construct(__v.as_pointer(), ());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                ready_33.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Later_int_ {
    #[offset(0)]
    pub v: i32,
}
impl Later_int_ {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_pointer();
        CxxVector::push_back(
            (ready_33.with(|v| v.as_pointer())).bind_lvalue(),
            (h).clone(),
        );
    }
    pub fn await_resume(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return field!(this, v).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(32)]
    pub v: Vec<i8>,
}
impl Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_pointer();
        CxxVector::push_back(
            (ready_33.with(|v| v.as_pointer())).bind_lvalue(),
            (h).clone(),
        );
    }
    pub fn await_resume(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        __return.write(field!(this, v).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        return;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<Later_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Later_P_ {
    #[offset(0)]
    #[byte_size(40)]
    pub v: P,
}
impl Later_P_ {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_pointer();
        CxxVector::push_back(
            (ready_33.with(|v| v.as_pointer())).bind_lvalue(),
            (h).clone(),
        );
    }
    pub fn await_resume(this: LvalueRef<Self>, __return: Ptr<P>) {
        let this = this.as_pointer();
        P::constructor_3(__return.clone(), RvalueRef::bind(field_ptr!(this, v)));
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        P::constructor_1(field_ptr!(this, v));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Later_P_>) {
        let _a0 = _a0.as_pointer();
        P::constructor_3(field_ptr!(this, v), RvalueRef::bind(field_ptr!(_a0, v)));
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct Later_std_unique_ptr_int__std_default_delete_int___ {
    #[offset(0)]
    #[byte_size(8)]
    pub v: std_unique_ptr_int__std_default_delete_int__,
}
impl Later_std_unique_ptr_int__std_default_delete_int___ {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_pointer();
        CxxVector::push_back(
            (ready_33.with(|v| v.as_pointer())).bind_lvalue(),
            (h).clone(),
        );
    }
    pub fn await_resume(
        this: LvalueRef<Self>,
        __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let this = this.as_pointer();
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            __return.clone(),
            RvalueRef::bind(field_ptr!(this, v)),
        );
        return;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<Later_std_unique_ptr_int__std_default_delete_int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            field_ptr!(this, v),
            RvalueRef::bind(field_ptr!(_a0, v)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_unique_ptr_int__std_default_delete_int__::construct_1(field_ptr!(this, v));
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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Later_std_vector_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl Later_std_vector_int__std_allocator_int___ {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_pointer();
        CxxVector::push_back(
            (ready_33.with(|v| v.as_pointer())).bind_lvalue(),
            (h).clone(),
        );
    }
    pub fn await_resume(this: LvalueRef<Self>, __return: Ptr<CxxVector<i32>>) {
        let this = this.as_pointer();
        CxxVector::construct(__return.clone(), ((field_ptr!(this, v)).bind_rvalue(),));
        return;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<Later_std_vector_int__std_allocator_int___>,
    ) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(field_ptr!(this, v), ((field_ptr!(_a0, v)).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, v), ());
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
#[byte_size(1)]
pub struct Later_bool_ {
    #[offset(0)]
    pub v: bool,
}
impl Later_bool_ {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_pointer();
        CxxVector::push_back(
            (ready_33.with(|v| v.as_pointer())).bind_lvalue(),
            (h).clone(),
        );
    }
    pub fn await_resume(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return field!(this, v).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Later_std_shared_ptr_Loc__ {
    #[offset(0)]
    #[byte_size(16)]
    pub v: std_shared_ptr_Loc_,
}
impl Later_std_shared_ptr_Loc__ {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_pointer();
        CxxVector::push_back(
            (ready_33.with(|v| v.as_pointer())).bind_lvalue(),
            (h).clone(),
        );
    }
    pub fn await_resume(this: LvalueRef<Self>, __return: Ptr<std_shared_ptr_Loc_>) {
        let this = this.as_pointer();
        std_shared_ptr_Loc_::constructor_12(__return.clone(), RvalueRef::bind(field_ptr!(this, v)));
        return;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Later_std_shared_ptr_Loc__>>) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_Loc_::constructor_10(
            field_ptr!(this, v),
            LvalueRef::bind(field_ptr!(_a0, v)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Later_std_shared_ptr_Loc__>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_Loc_::constructor_12(
            field_ptr!(this, v),
            RvalueRef::bind(field_ptr!(_a0, v)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Later_std_shared_ptr_Loc__ {
    fn default() -> Self {
        {
            Later_std_shared_ptr_Loc__ {
                v: <std_shared_ptr_Loc_>::default(),
            }
        }
    }
}
pub fn later_34(mut v: i32) -> Later_int_ {
    return Later_int_ { v: v };
}
pub fn later_35(
    __return: Ptr<Later_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    v: ParameterObject<Vec<i8>>,
) {
    let v = v.as_pointer();
    __return.write(
        Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
            v: v.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
        },
    );
    return;
}
pub fn later_36(__return: Ptr<Later_P_>, v: ParameterObject<P>) {
    let v = v.as_pointer();
    {
        P::constructor_3(
            field_ptr!(__return.clone(), v),
            RvalueRef::bind((v).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __field = field_ptr!(__return.clone(), v);
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
            }
        });
    };
    return;
}
pub fn later_37(
    __return: Ptr<Later_std_unique_ptr_int__std_default_delete_int___>,
    v: ParameterObject<std_unique_ptr_int__std_default_delete_int__>,
) {
    let v = v.as_pointer();
    {
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            field_ptr!(__return.clone(), v),
            RvalueRef::bind((v).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __field = field_ptr!(__return.clone(), v);
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
            }
        });
    };
    return;
}
pub fn later_38(
    __return: Ptr<Later_std_vector_int__std_allocator_int___>,
    v: ParameterObject<CxxVector<i32>>,
) {
    let v = v.as_pointer();
    {
        CxxVector::construct(
            field_ptr!(__return.clone(), v),
            (((v).clone()).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __field = field_ptr!(__return.clone(), v);
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
            }
        });
    };
    return;
}
pub fn later_39(mut v: bool) -> Later_bool_ {
    return Later_bool_ { v: v };
}
pub fn later_40(
    __return: Ptr<Later_std_shared_ptr_Loc__>,
    v: ParameterObject<std_shared_ptr_Loc_>,
) {
    let v = v.as_pointer();
    {
        std_shared_ptr_Loc_::constructor_12(
            field_ptr!(__return.clone(), v),
            RvalueRef::bind((v).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __field = field_ptr!(__return.clone(), v);
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
            }
        });
    };
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Job_promise_type {}
impl Job_promise_type {
    pub fn get_return_object(this: LvalueRef<Self>) -> Job {
        let this = this.as_pointer();
        return <Job>::default();
    }
    pub fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_pointer();
        return <std_suspend_never>::default();
    }
    pub fn final_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_pointer();
        return <std_suspend_never>::default();
    }
    pub fn return_void(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::terminate();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Job {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct P {
    #[offset(0)]
    pub x: i32,
    #[offset(8)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl P {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<P>) {
        let _a0 = _a0.as_pointer();
        field!(this, x).write({ (*_a0.upgrade().deref()).x });
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, x).write(0_i32);
        field!(this, s).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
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
#[byte_size(8)]
pub struct V {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<V_VTable>,
}
pub struct V_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<V>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<V>),
    pub __destroy: fn(Ptr<V>),
    pub f: fn(LvalueRef<V>, i32, ParameterObject<Vec<i8>>) -> i32,
}
impl V {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<V>(c"1V"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this, __a0, __a1| V::f(LvalueRef::bind(__this.as_pointer()), __a0, __a1),
    };
    pub fn f_virtual(this: LvalueRef<V>, __a0: i32, __a1: ParameterObject<Vec<i8>>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().f;
        __f(this, __a0, __a1)
    }
}
impl V {
    fn delete_virtual(__p: Ptr<V>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl V {
    fn destroy_virtual(this: LvalueRef<V>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl V {
    pub fn f(this: LvalueRef<Self>, mut a: i32, b: ParameterObject<Vec<i8>>) -> i32 {
        let b = b.as_pointer();
        let this = this.as_pointer();
        return a + (((*b.upgrade().deref()).len() - 1) as i32);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<V>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&V::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&V::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct W {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: V,
}
impl W {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<W>(c"1W"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<W>(offset_of_field!(W, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<W>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<W>(offset_of_field!(W, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<W>(offset_of_field!(W, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this, __a0, __a1| {
            W::f(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<W>(offset_of_field!(W, __base)),
                ),
                __a0,
                __a1,
            )
        },
    };
    pub fn f_virtual(this: LvalueRef<W>, __a0: i32, __a1: ParameterObject<Vec<i8>>) -> i32 {
        V::f_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl W {
    fn delete_virtual(__p: Ptr<W>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl W {
    fn destroy_virtual(this: LvalueRef<W>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl W {
    pub fn f(this: LvalueRef<Self>, mut a: i32, b: ParameterObject<Vec<i8>>) -> i32 {
        let b = b.as_pointer();
        let this = this.as_pointer();
        return a * (((*b.upgrade().deref()).len() - 1) as i32);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W>>) {
        let _a0 = _a0.const_cast();
        V::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&W::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_pointer();
        V::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&W::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        V::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&W::__VTABLE_0));
    }
}
pub fn three_41(mut a: i32, mut b: i32, mut c: i32) -> i32 {
    return ((a * 100) + (b * 10)) + c;
}
pub fn exprs_42() -> Job {
    let __promise = Ptr::alloc(<Job_promise_type>::default());
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    let __object = { Job_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        __promise.delete();
                    }
                });
                {
                    temporary!(__tmp_14: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_0: Ptr<std_suspend_never> = temporary!(
                            __tmp_14 = Rc::new(RefCell::new({
                                Job_promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_0).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_0 = __awaiter_0.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_15: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_0).clone()),
                                                {
                                                    std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_0).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { object!(v,  CxxVector<i32>  , |v| CxxVector::construct( v.clone() , ()) ); ;
;
{ temporary!(__tmp_17: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let mut __tmp_16 = { { let __awaiter_1: Ptr< Later_int_ >  = temporary!(__tmp_17 = Rc::new(RefCell::new(  { later_34 ( 3 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_1 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_1 = __awaiter_1.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_18: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_1 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_18 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_1 ).clone()) , ) } ) }  }; CxxVector::push_back((v .as_pointer() ).bind_lvalue(),  __tmp_16  ) } } ;
CxxVector::push_back((v .as_pointer() ).bind_lvalue(),  4  ) ;
{ temporary!(__tmp_20: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let mut __tmp_19 = { ( { let __awaiter_2: Ptr< Later_int_ >  = temporary!(__tmp_20 = Rc::new(RefCell::new(  { later_34 ( 1 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_2 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_2 = __awaiter_2.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_21: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_2 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_2 ).clone()) , ) } ) } as usize )  };  { ( *v.borrow()  ).element( __tmp_19  ) }  } .write( 5 ) } ;
{ temporary!(__tmp_22: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs = { let __awaiter_3: Ptr< Later_int_ >  = temporary!(__tmp_22 = Rc::new(RefCell::new(  { later_34 ( 10 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_3 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_3 = __awaiter_3.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_23: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_3 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_3 ).clone()) , ) } ) } ;
{ ({ ( *v.borrow()  ).element( 0_usize  ) }) .with_mut(|__v| *__v = *__v + __rhs) } } ;
printf!( b"%d %d\n" ,  ({ ( *v.borrow()  ).element( 0_usize  ) }) .read()  ,  ({ ( *v.borrow()  ).element( 1_usize  ) }) .read()  ) ;
object!(m, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_1()); ;
;
{ temporary!(__tmp_24: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_27: Value<Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_26: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs = { let __awaiter_4: Ptr< Later_int_ >  = temporary!(__tmp_24 = Rc::new(RefCell::new(  { later_34 ( 6 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_4 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_4 = __awaiter_4.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_25: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_4 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_4 ).clone()) , ) } ) } ;
(  { let __object = m .as_pointer() ; temporary!(__tmp_26, { let __awaiter_5: Ptr< Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  = temporary!(__tmp_27,   { temporary!(__tmp_28 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"k" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); later_35 ( __tmp_27.as_pointer() , ParameterObject::bind(__tmp_28.as_pointer()) , ) }   ) ;if !(  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind((__awaiter_5 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_5 = __awaiter_5.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_29: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind((__awaiter_5 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind((__awaiter_5 ).clone()) , __tmp_26.as_pointer() , ) } ) } ); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_26.as_pointer() ) , ) }   ).as_pointer() .write( __rhs ) } ;
{ temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  { temporary!(__tmp_30 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"k" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ :: operator_index_5 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_30.as_pointer() ) , ) }   ).as_pointer() .with_mut(|__v| __v. postfix_inc ()) } ;
{ temporary!(__tmp_34: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_38: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_37: Value<Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_36: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_44: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_43: Value<Later_P_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_42: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ match (match ({ { let mut __tmp_33 = {  (  { temporary!(__tmp_34 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"k" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ :: operator_index_5 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_34.as_pointer() ) , ) }   ).as_pointer().read()   }; libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put( __tmp_33  )); } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));libcc2rs::cout() } } , temporary!(__tmp_36, { let __awaiter_6: Ptr< Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  = temporary!(__tmp_37,   { temporary!(__tmp_38 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"str" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); later_35 ( __tmp_37.as_pointer() , ParameterObject::bind(__tmp_38.as_pointer()) , ) }   ) ;if !(  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind((__awaiter_6 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_6 = __awaiter_6.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_39: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind((__awaiter_6 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_39 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind((__awaiter_6 ).clone()) , __tmp_36.as_pointer() , ) } ) } ),) { (__tmp_32, __tmp_35,) => { {__tmp_32.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes( &(*__tmp_35.upgrade().deref())  )));(__tmp_32 ).clone()} } } ,   match temporary!(__tmp_42, { let __awaiter_7: Ptr< Later_P_ >  = temporary!(__tmp_43,   { temporary!(__tmp_44 = Rc::new(RefCell::new(P { x : 1 , s : {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"ps" ) ).to_c_bytes(); __bytes.push(0); __bytes} , } ))); later_36 ( __tmp_43.as_pointer() , ParameterObject::bind(__tmp_44.as_pointer()) , ) }   ) ;if !(  { Later_P_::await_ready ( LvalueRef::bind((__awaiter_7 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_7 = __awaiter_7.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_45: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_P_::await_suspend ( LvalueRef::bind((__awaiter_7 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_P_::await_resume ( LvalueRef::bind((__awaiter_7 ).clone()) , __tmp_42.as_pointer() , ) } ) } ) { __tmp_41 => field_ref!(__tmp_41, s).as_pointer() }   ,) { (__tmp_31, __tmp_40,) => { {__tmp_31.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes( &(*__tmp_40.upgrade().deref())  )));} } } ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } } ;
{ temporary!(__tmp_49: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_48: Value<Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_47: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_51: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_53: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));printf!( b"%s %d\n" , match (temporary!(__tmp_47, { let __awaiter_8: Ptr< Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  = temporary!(__tmp_48,   { temporary!(__tmp_49 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"cstr" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); later_35 ( __tmp_48.as_pointer() , ParameterObject::bind(__tmp_49.as_pointer()) , ) }   ) ;if !(  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind((__awaiter_8 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_8 = __awaiter_8.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_50: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind((__awaiter_8 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_50 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind((__awaiter_8 ).clone()) , __tmp_47.as_pointer() , ) } ) } ),) { (__tmp_46,) => {  __tmp_46 .decay()  } } ,   { three_41 ( 1 , { let __awaiter_9: Ptr< Later_int_ >  = temporary!(__tmp_51 = Rc::new(RefCell::new(  { later_34 ( 2 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_9 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_9 = __awaiter_9.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_52: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_9 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_52 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_9 ).clone()) , ) } ) } , { let __awaiter_10: Ptr< Later_int_ >  = temporary!(__tmp_53 = Rc::new(RefCell::new(  { later_34 ( 3 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_10 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_10 = __awaiter_10.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_54: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_10 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_54 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_10 ).clone()) , ) } ) } , ) }   ) } ;
object!(p,  P  , |p| { temporary!(__tmp_55: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_58: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_57: Value<Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ (field_ptr!(p.clone(), x)).write({ let __awaiter_11: Ptr< Later_int_ >  = temporary!(__tmp_55 = Rc::new(RefCell::new(  { later_34 ( 8 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_11 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_11 = __awaiter_11.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_56: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_11 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_56 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_11 ).clone()) , ) } ) } ) ;
{ let __awaiter_12: Ptr< Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  = temporary!(__tmp_57,   { temporary!(__tmp_58 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"agg" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); later_35 ( __tmp_57.as_pointer() , ParameterObject::bind(__tmp_58.as_pointer()) , ) }   ) ;if !(  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind((__awaiter_12 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_12 = __awaiter_12.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_59: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind((__awaiter_12 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_59 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind((__awaiter_12 ).clone()) , field_ptr!(p.clone(), s) , ) } ) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = field_ptr!(p.clone(), s); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0))); } }); }  }); ;
;
{ temporary!(__tmp_60: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs =   { let __awaiter_13: Ptr< Later_int_ >  = temporary!(__tmp_60 = Rc::new(RefCell::new(  { later_34 ( 9 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_13 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_13 = __awaiter_13.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_61: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_13 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_61 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_13 ).clone()) , ) } ) } + { (*p.borrow()) . x  }   ;
(*p.borrow_mut()) . x = __rhs } ;
{ temporary!(__tmp_65: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_64: Value<Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_63: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));match (temporary!(__tmp_63, { let __awaiter_14: Ptr< Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  = temporary!(__tmp_64,   { temporary!(__tmp_65 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"+" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); later_35 ( __tmp_64.as_pointer() , ParameterObject::bind(__tmp_65.as_pointer()) , ) }   ) ;if !(  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind((__awaiter_14 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_14 = __awaiter_14.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_66: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind((__awaiter_14 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_66 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind((__awaiter_14 ).clone()) , __tmp_63.as_pointer() , ) } ) } ),) { (__tmp_62,) => { {((*p.borrow_mut()) . s ).append_chars(( *__tmp_62.upgrade().deref()  ).chars());} } } } ;
printf!( b"%d %s\n" , { (*p.borrow()) . x  } ,  field_ref!(p .as_pointer() , s).decay()   ) ;
object!(w,  std_unique_ptr_V__std_default_delete_V__  , |w| { temporary!(__tmp_67: Value<std_unique_ptr_W__std_default_delete_W__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unique_ptr_V__std_default_delete_V__::constructor_7_1(w.clone(), RvalueRef::bind(temporary!(__tmp_67,   { make_unique_25 ( __tmp_67.as_pointer() , ) }   ) ))  }); ;
;
{ temporary!(__tmp_68: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_72: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_71: Value<Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_70: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));printf!( b"%d\n" ,   { let __object =   { std_unique_ptr_V__std_default_delete_V__ :: operator_arrow ( LvalueRef::bind(w .as_pointer() ) , ) }   ; let _a: i32  = { let __awaiter_15: Ptr< Later_int_ >  = temporary!(__tmp_68 = Rc::new(RefCell::new(  { later_34 ( 7 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_15 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_15 = __awaiter_15.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_69: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_15 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_69 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_15 ).clone()) , ) } ) } ; temporary!(__tmp_70, { let __awaiter_16: Ptr< Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  = temporary!(__tmp_71,   { temporary!(__tmp_72 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"four" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); later_35 ( __tmp_71.as_pointer() , ParameterObject::bind(__tmp_72.as_pointer()) , ) }   ) ;if !(  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind((__awaiter_16 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_16 = __awaiter_16.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_73: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind((__awaiter_16 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_73 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind((__awaiter_16 ).clone()) , __tmp_70.as_pointer() , ) } ) } ); V::f_virtual ( LvalueRef::bind(__object) , _a , ParameterObject::bind(__tmp_70.as_pointer()) , ) }   ) } ;
object!(up,  std_unique_ptr_int__std_default_delete_int__  , |up| { temporary!(__tmp_76: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_75: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_74: Value<Later_std_unique_ptr_int__std_default_delete_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_17: Ptr< Later_std_unique_ptr_int__std_default_delete_int___ >  = temporary!(__tmp_74,   { temporary!(__tmp_75,   { temporary!(__tmp_76 = Rc::new(RefCell::new(11 ))); make_unique_26 ( __tmp_75.as_pointer() , RvalueRef ::bind ( __tmp_76.as_pointer() ) , ) }   ); later_37 ( __tmp_74.as_pointer() , ParameterObject::bind(__tmp_75.as_pointer()) , ) }   ) ;if !(  { Later_std_unique_ptr_int__std_default_delete_int___::await_ready ( LvalueRef::bind((__awaiter_17 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_17 = __awaiter_17.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_77: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_std_unique_ptr_int__std_default_delete_int___::await_suspend ( LvalueRef::bind((__awaiter_17 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_77 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_std_unique_ptr_int__std_default_delete_int___::await_resume ( LvalueRef::bind((__awaiter_17 ).clone()) , up.clone() , ) } ) }  }); ;
;
{ temporary!(__tmp_78: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs = { let __awaiter_18: Ptr< Later_int_ >  = temporary!(__tmp_78 = Rc::new(RefCell::new(  { later_34 ( 1 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_18 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_18 = __awaiter_18.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_79: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_18 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_79 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_18 ).clone()) , ) } ) } ;
{ (  { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(up .as_pointer() ) , ) }   ).as_pointer().with_mut(|__v| *__v = *__v + __rhs) } } ;
printf!( b"%d\n" ,  (  { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(up .as_pointer() ) , ) }   ).as_pointer().read()  ) ;
let arr : Value<Box<[ i32 ]> > = Rc::new(RefCell::new({ temporary!(__tmp_80: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_82: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Box::<[_]>::from( [ { let __awaiter_19: Ptr< Later_int_ >  = temporary!(__tmp_80 = Rc::new(RefCell::new(  { later_34 ( 1 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_19 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_19 = __awaiter_19.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_81: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_19 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_81 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_19 ).clone()) , ) } ) } , 2 , { let __awaiter_20: Ptr< Later_int_ >  = temporary!(__tmp_82 = Rc::new(RefCell::new(  { later_34 ( 3 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_20 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_20 = __awaiter_20.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_83: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_20 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_83 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_20 ).clone()) , ) } ) } , ] ) } )) ;
;
;
let mut q : Ptr< i32 > = arr .decay() ;
;
;
{ temporary!(__tmp_84: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs = { let __awaiter_21: Ptr< Later_int_ >  = temporary!(__tmp_84 = Rc::new(RefCell::new(  { later_34 ( 20 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_21 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_21 = __awaiter_21.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_85: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_21 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_85 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_21 ).clone()) , ) } ) } ;
q . postfix_inc () .write( __rhs ) } ;
printf!( b"%d %d %d %d\n" , (*arr.borrow()) [(0 ) as usize] , (*arr.borrow()) [(1 ) as usize] , (*arr.borrow()) [(2 ) as usize] ,   ( ( (q ).clone() - arr .decay() ) as i64 ) as i32   ) ;
{ let mut i : i32 = { temporary!(__tmp_86: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_22: Ptr< Later_int_ >  = temporary!(__tmp_86 = Rc::new(RefCell::new(  { later_34 ( 0 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_22 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_22 = __awaiter_22.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_87: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_22 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_87 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_22 ).clone()) , ) } ) } } ;
;
;
'loop_: while { temporary!(__tmp_88: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  i < { let __awaiter_23: Ptr< Later_int_ >  = temporary!(__tmp_88 = Rc::new(RefCell::new(  { later_34 ( 2 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_23 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_23 = __awaiter_23.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_89: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_23 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_89 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_23 ).clone()) , ) } ) }   } { 'for_body: { printf!( b"i%d " , i ) ;
} { temporary!(__tmp_90: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));i += { let __awaiter_24: Ptr< Later_int_ >  = temporary!(__tmp_90 = Rc::new(RefCell::new(  { later_34 ( 1 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_24 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_24 = __awaiter_24.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_91: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_24 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_91 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_24 ).clone()) , ) } ) } } ;
} } { temporary!(__tmp_92: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init()))); let __range1 : Ptr< CxxVector<i32> > = { temporary!(__tmp_96: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_95: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_94: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_93: Value<Later_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_92, { let __awaiter_25: Ptr< Later_std_vector_int__std_allocator_int___ >  = temporary!(__tmp_93,   { temporary!(__tmp_94, CxxVector::construct( __tmp_94.as_pointer() , ((temporary!(__tmp_95 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_96 = Rc::new(RefCell::new(Box::<[_]>::from( [ 1 , 2 , 3 , ] ) ))).decay()  , 3) )))).bind_parameter_object(),)) ); later_38 ( __tmp_93.as_pointer() , ParameterObject::bind(__tmp_94.as_pointer()) , ) }   ) ;if !(  { Later_std_vector_int__std_allocator_int___::await_ready ( LvalueRef::bind((__awaiter_25 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_25 = __awaiter_25.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_97: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_std_vector_int__std_allocator_int___::await_suspend ( LvalueRef::bind((__awaiter_25 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_97 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_std_vector_int__std_allocator_int___::await_resume ( LvalueRef::bind((__awaiter_25 ).clone()) , __tmp_92.as_pointer() , ) } ) } ) } ;
;
;
let __begin1 : Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(( *__range1.upgrade().deref()  ).begin() )) ;
;
;
let __end1 : Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(( *__range1.upgrade().deref()  ).end() )) ;
;
;
'loop_: for _ in Iterator::new( (__begin1 .as_pointer() ).bind_lvalue() , (__end1 .as_pointer() ).bind_lvalue_const() ) { let x : Ptr< i32 > = (Indirection::indirection((__begin1 .as_pointer() ).bind_lvalue_const())).as_pointer() ;
;
;
{ temporary!(__tmp_98: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));printf!( b"x%d " ,  {  x.read()   } + { { let __awaiter_26: Ptr< Later_int_ >  = temporary!(__tmp_98 = Rc::new(RefCell::new(  { later_34 ( 1 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_26 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_26 = __awaiter_26.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_99: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_26 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_99 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_26 ).clone()) , ) } ) }  }  ) } ;
} } {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"" ) ).to_c_u8_bytes(); __bytes.push(b'\n'); match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() { true => __bytes.len() as i32, false => -1, }} ;
{ let mut k : i32 = { temporary!(__tmp_100: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_27: Ptr< Later_int_ >  = temporary!(__tmp_100 = Rc::new(RefCell::new(  { later_34 ( 5 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_27 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_27 = __awaiter_27.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_101: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_27 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_101 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_27 ).clone()) , ) } ) } } ;
;
;
if   k > 4   { printf!( b"k %d\n" , k ) ;
} } { object!(t,  Vec<i8>  , |t| { temporary!(__tmp_103: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_102: Value<Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_28: Ptr< Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  = temporary!(__tmp_102,   { temporary!(__tmp_103 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"t" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); later_35 ( __tmp_102.as_pointer() , ParameterObject::bind(__tmp_103.as_pointer()) , ) }   ) ;if !(  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind((__awaiter_28 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_28 = __awaiter_28.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_104: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind((__awaiter_28 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_104 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind((__awaiter_28 ).clone()) , t.clone() , ) } ) }  }); ;
;
if { temporary!(__tmp_108: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_107: Value<Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_106: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));match (temporary!(__tmp_106, { let __awaiter_29: Ptr< Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  = temporary!(__tmp_107,   { temporary!(__tmp_108 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"t" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); later_35 ( __tmp_107.as_pointer() , ParameterObject::bind(__tmp_108.as_pointer()) , ) }   ) ;if !(  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind((__awaiter_29 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_29 = __awaiter_29.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_109: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind((__awaiter_29 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_109 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind((__awaiter_29 ).clone()) , __tmp_106.as_pointer() , ) } ) } ),) { (__tmp_105,) => { (&(*t.borrow()) ) == (&(*__tmp_105.upgrade().deref()) ) } } } { {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"same" ) ).to_c_u8_bytes(); __bytes.push(b'\n'); match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() { true => __bytes.len() as i32, false => -1, }} ;
} } let joined : Value<Vec<i8> > = Rc::new(RefCell::new({ temporary!(__tmp_115: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_114: Value<Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_113: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_111: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_120: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_119: Value<Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_118: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));match (temporary!(__tmp_111 = Rc::new(RefCell::new(match (temporary!(__tmp_113, { let __awaiter_30: Ptr< Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  = temporary!(__tmp_114,   { temporary!(__tmp_115 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); later_35 ( __tmp_114.as_pointer() , ParameterObject::bind(__tmp_115.as_pointer()) , ) }   ) ;if !(  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind((__awaiter_30 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_30 = __awaiter_30.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_116: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind((__awaiter_30 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_116 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind((__awaiter_30 ).clone()) , __tmp_113.as_pointer() , ) } ) } ),) { (__tmp_112,) => { {let mut __tmp2 =  __tmp_112.with_mut(|__v: &mut Vec<i8>| __v.take_chars())  ; __tmp2.pop(); (Ptr::<i8 >::from_string_literal(b"b" ) ).with_c_str(|__s| __tmp2.extend_from_slice(__s)); __tmp2.push(0); __tmp2} } } ))), temporary!(__tmp_118, { let __awaiter_31: Ptr< Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  = temporary!(__tmp_119,   { temporary!(__tmp_120 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"c" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); later_35 ( __tmp_119.as_pointer() , ParameterObject::bind(__tmp_120.as_pointer()) , ) }   ) ;if !(  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind((__awaiter_31 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_31 = __awaiter_31.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_121: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind((__awaiter_31 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_121 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind((__awaiter_31 ).clone()) , __tmp_118.as_pointer() , ) } ) } ),) { (__tmp_110, __tmp_117,) => { {let mut __s =  __tmp_110.with_mut(|__v: &mut Vec<i8>| __v.take_chars())  ; __s.append_chars(( *__tmp_117.upgrade().deref()  ).chars()); __s} } } } )) ;
;
let _dtor_joined = DestroyGuard::new(&joined) ;
;
{let mut __bytes = ( joined .decay()   ).to_c_u8_bytes(); __bytes.push(b'\n'); match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() { true => __bytes.len() as i32, false => -1, }} ;
let fn_ : Value<FnPtr<fn(i32 ,) -> i32 > > = { temporary!(__tmp_122: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Rc::new(RefCell::new(lambda! ( { let a : Value<i32 > = Rc::new(RefCell::new({ let __awaiter_32: Ptr< Later_int_ >  = temporary!(__tmp_122 = Rc::new(RefCell::new(  { later_34 ( 2 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_32 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_32 = __awaiter_32.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_123: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_32 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_123 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_32 ).clone()) , ) } ) } )) ;
} , | mut b : i32 , | -> i32 { return   (*a.borrow()) * b   ;
} ) )) } ;
;
;
{ temporary!(__tmp_124: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));printf!( b"%d\n" ,   { (*fn_.borrow()) .call ( { let __awaiter_33: Ptr< Later_int_ >  = temporary!(__tmp_124 = Rc::new(RefCell::new(  { later_34 ( 21 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_33 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_33 = __awaiter_33.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_125: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_33 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_125 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_33 ).clone()) , ) } ) } , ) }   ) } ;
let mut raw_ : Ptr< P > = { temporary!(__tmp_126: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Ptr::alloc( P { x : { let __awaiter_34: Ptr< Later_int_ >  = temporary!(__tmp_126 = Rc::new(RefCell::new(  { later_34 ( 1 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_34 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_34 = __awaiter_34.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_127: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_34 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_127 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_34 ).clone()) , ) } ) } , s : {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"heap" ) ).to_c_bytes(); __bytes.push(0); __bytes} , } ) } ;
;
;
{ temporary!(__tmp_128: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs = { let __awaiter_35: Ptr< Later_int_ >  = temporary!(__tmp_128 = Rc::new(RefCell::new(  { later_34 ( 3 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_35 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_35 = __awaiter_35.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_129: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_35 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_129 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_35 ).clone()) , ) } ) } ;
{ field!(raw_ , x).with_mut(|__v| *__v = *__v << __rhs) } } ;
printf!( b"%d %s\n" , field!(raw_ , x).read() ,  field_ref!(raw_ , s).decay()   ) ;
{ let __p = (raw_ ).clone() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
object!(sf,  std_function_int__int__  , |sf| { temporary!(__tmp_130: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_function_int__int__::constructor_5_1(sf.clone(), RvalueRef::bind(temporary!(__tmp_130 = Rc::new(RefCell::new(lambda! ( { let v : Ptr< CxxVector<i32> > = v .as_pointer() ;
} , | mut z : i32 , | -> i32 { return   z + (({ ( *v.upgrade().deref()  ).element( 0_usize  ) }) .read())   ;
} ) ))) ))  }); ;
;
{ temporary!(__tmp_131: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));printf!( b"%d\n" ,   { std_function_int__int__ :: operator_call ( LvalueRef::bind(sf .as_pointer() ) , { let __awaiter_36: Ptr< Later_int_ >  = temporary!(__tmp_131 = Rc::new(RefCell::new(  { later_34 ( 1 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_36 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_36 = __awaiter_36.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_132: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_36 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_132 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_36 ).clone()) , ) } ) } , ) }   ) } ;
{ temporary!(__tmp_133: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_134: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_136: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_135: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));printf!( b"%zu\n" ,   { temporary!(__tmp_133 = Rc::new(RefCell::new(( *v.borrow()  ).begin() ))); temporary!(__tmp_134 = Rc::new(RefCell::new(( *v.borrow()  ).end() ))); temporary!(__tmp_135 = Rc::new(RefCell::new({ let __awaiter_37: Ptr< Later_int_ >  = temporary!(__tmp_136 = Rc::new(RefCell::new(  { later_34 ( 13 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_37 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_37 = __awaiter_37.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_137: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_37 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_137 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_37 ).clone()) , ) } ) } ))); count_43 ( ParameterObject::bind(__tmp_133.as_pointer()) , ParameterObject::bind(__tmp_134.as_pointer()) , LvalueRef ::bind ( __tmp_135.as_pointer() ) , ) }   ) } ;
let mut b : bool = { temporary!(__tmp_138: Value<Later_bool_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_140: Value<Later_bool_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { let __awaiter_38: Ptr< Later_bool_ >  = temporary!(__tmp_138 = Rc::new(RefCell::new(  { later_39 ( false , ) }   ))) ;if !(  { Later_bool_::await_ready ( LvalueRef::bind((__awaiter_38 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_38 = __awaiter_38.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_139: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_bool_::await_suspend ( LvalueRef::bind((__awaiter_38 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_139 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_bool_::await_resume ( LvalueRef::bind((__awaiter_38 ).clone()) , ) } ) } ) || ( { let __awaiter_39: Ptr< Later_bool_ >  = temporary!(__tmp_140 = Rc::new(RefCell::new(  { later_39 ( true , ) }   ))) ;if !(  { Later_bool_::await_ready ( LvalueRef::bind((__awaiter_39 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_39 = __awaiter_39.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_141: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_bool_::await_suspend ( LvalueRef::bind((__awaiter_39 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_141 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_bool_::await_resume ( LvalueRef::bind((__awaiter_39 ).clone()) , ) } ) } ) } ;
;
;
let mut c : bool = { temporary!(__tmp_142: Value<Later_bool_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_144: Value<Later_bool_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { let __awaiter_40: Ptr< Later_bool_ >  = temporary!(__tmp_142 = Rc::new(RefCell::new(  { later_39 ( false , ) }   ))) ;if !(  { Later_bool_::await_ready ( LvalueRef::bind((__awaiter_40 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_40 = __awaiter_40.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_143: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_bool_::await_suspend ( LvalueRef::bind((__awaiter_40 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_143 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_bool_::await_resume ( LvalueRef::bind((__awaiter_40 ).clone()) , ) } ) } ) && ( { let __awaiter_41: Ptr< Later_bool_ >  = temporary!(__tmp_144 = Rc::new(RefCell::new(  { later_39 ( true , ) }   ))) ;if !(  { Later_bool_::await_ready ( LvalueRef::bind((__awaiter_41 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_41 = __awaiter_41.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_145: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_bool_::await_suspend ( LvalueRef::bind((__awaiter_41 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_145 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_bool_::await_resume ( LvalueRef::bind((__awaiter_41 ).clone()) , ) } ) } ) } ;
;
;
{ temporary!(__tmp_146: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_148: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));printf!( b"%d %d %d\n" ,   b as i32   ,   c as i32   , { { let __awaiter_42: Ptr< Later_int_ >  = temporary!(__tmp_146 = Rc::new(RefCell::new(  { later_34 ( 1 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_42 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_42 = __awaiter_42.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_147: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_42 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_147 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_42 ).clone()) , ) } ) } ;
{ let __awaiter_43: Ptr< Later_int_ >  = temporary!(__tmp_148 = Rc::new(RefCell::new(  { later_34 ( 2 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_43 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_43 = __awaiter_43.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_149: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_43 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_149 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_43 ).clone()) , ) } ) } } ) } ;
temporary!(__tmp_150: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init()))); let ref_ : Ptr< Vec<i8> > = { temporary!(__tmp_152: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_151: Value<Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_150, { let __awaiter_44: Ptr< Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  = temporary!(__tmp_151,   { temporary!(__tmp_152 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"extended" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); later_35 ( __tmp_151.as_pointer() , ParameterObject::bind(__tmp_152.as_pointer()) , ) }   ) ;if !(  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind((__awaiter_44 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_44 = __awaiter_44.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_153: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind((__awaiter_44 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_153 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind((__awaiter_44 ).clone()) , __tmp_150.as_pointer() , ) } ) } ) } ;
;
;
{ temporary!(__tmp_154: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_45: Ptr< Later_int_ >  = temporary!(__tmp_154 = Rc::new(RefCell::new(  { later_34 ( 0 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_45 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_45 = __awaiter_45.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_155: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_45 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_155 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_45 ).clone()) , ) } ) } } ;
{let mut __bytes = ( ref_ .decay()  ).to_c_u8_bytes(); __bytes.push(b'\n'); match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() { true => __bytes.len() as i32, false => -1, }} ;
let ps : Value<Ptr< Vec<i8> > > = Rc::new(RefCell::new(  joined .as_pointer()   )) ;
;
;
{ temporary!(__tmp_159: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_158: Value<Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_157: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ match (temporary!(__tmp_157, { let __awaiter_46: Ptr< Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  = temporary!(__tmp_158,   { temporary!(__tmp_159 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"!" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); later_35 ( __tmp_158.as_pointer() , ParameterObject::bind(__tmp_159.as_pointer()) , ) }   ) ;if !(  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind((__awaiter_46 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_46 = __awaiter_46.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_160: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind((__awaiter_46 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_160 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind((__awaiter_46 ).clone()) , __tmp_157.as_pointer() , ) } ) } ),) { (__tmp_156,) => { {(*ps.borrow()) .with_mut(|__v: &mut Vec<i8>| __v.append_chars(( *__tmp_156.upgrade().deref()  ).chars()));} } } ;
 {let __s = (Ptr::<i8 >::from_string_literal(b"?" ) ).to_c_bytes(); (*ps.borrow()) .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));} } } ;
{let mut __bytes = ( { (*ps.borrow()) .decay() }  ).to_c_u8_bytes(); __bytes.push(b'\n'); match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() { true => __bytes.len() as i32, false => -1, }} ;
{ temporary!(__tmp_164: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_165: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_163: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let mut __tmp_161 = { match (temporary!(__tmp_163,   { temporary!(__tmp_164 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))); throwing_basic_string_construct_44 ( __tmp_163.as_pointer() ,   { let __awaiter_47: Ptr< Later_int_ >  = temporary!(__tmp_165 = Rc::new(RefCell::new(  { later_34 ( 3 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_47 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_47 = __awaiter_47.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_166: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_47 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_166 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_47 ).clone()) , ) } ) } as usize   ,   'z' as i8   , LvalueRef ::bind ( __tmp_164.as_pointer() ) , ) }   ),) { (__tmp_162,) => {  __tmp_162 .decay()  } }  }; let mut __bytes = (__tmp_161 ).to_c_u8_bytes(); __bytes.push(b'\n'); match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() { true => __bytes.len() as i32, false => -1, } } } ;
object!(loc,  Loc_27  , |loc| { temporary!(__tmp_167: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_169: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Loc_27::constructor_1(loc.clone(), { let __awaiter_48: Ptr< Later_int_ >  = temporary!(__tmp_167 = Rc::new(RefCell::new(  { later_34 ( 4 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_48 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_48 = __awaiter_48.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_168: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_48 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_168 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_48 ).clone()) , ) } ) } , { let __awaiter_49: Ptr< Later_int_ >  = temporary!(__tmp_169 = Rc::new(RefCell::new(  { later_34 ( 5 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_49 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_49 = __awaiter_49.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_170: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_49 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_170 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_49 ).clone()) , ) } ) } )  }); ;
;
{ temporary!(__tmp_171: Value<Later_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_176: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_177: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_175: Value<std_shared_ptr_Loc_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_174: Value<Later_std_shared_ptr_Loc__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_173: Value<std_shared_ptr_Loc_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs = { let __awaiter_50: Ptr< Later_int_ >  = temporary!(__tmp_171 = Rc::new(RefCell::new(  { later_34 ( 9 , ) }   ))) ;if !(  { Later_int_::await_ready ( LvalueRef::bind((__awaiter_50 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_50 = __awaiter_50.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_172: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_int_::await_suspend ( LvalueRef::bind((__awaiter_50 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_172 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_int_::await_resume ( LvalueRef::bind((__awaiter_50 ).clone()) , ) } ) } ;
field!(  { std_shared_ptr_Loc_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_173, { let __awaiter_51: Ptr< Later_std_shared_ptr_Loc__ >  = temporary!(__tmp_174,   { temporary!(__tmp_175,   { temporary!(__tmp_176 = Rc::new(RefCell::new(6 ))); temporary!(__tmp_177 = Rc::new(RefCell::new(7 ))); make_shared_28 ( __tmp_175.as_pointer() , RvalueRef ::bind ( __tmp_176.as_pointer() ) , RvalueRef ::bind ( __tmp_177.as_pointer() ) , ) }   ); later_40 ( __tmp_174.as_pointer() , ParameterObject::bind(__tmp_175.as_pointer()) , ) }   ) ;if !(  { Later_std_shared_ptr_Loc__::await_ready ( LvalueRef::bind((__awaiter_51 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_51 = __awaiter_51.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_178: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Later_std_shared_ptr_Loc__::await_suspend ( LvalueRef::bind((__awaiter_51 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_178 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Later_std_shared_ptr_Loc__::await_resume ( LvalueRef::bind((__awaiter_51 ).clone()) , __tmp_173.as_pointer() , ) } ) } )) , ) }   , a) .write( __rhs ) } ;
} ( { Job_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Job_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_179: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_52: Ptr<std_suspend_never> = temporary!(
                            __tmp_179 = Rc::new(RefCell::new({
                                Job_promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_52).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_52 = __awaiter_52.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_180: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_52).clone()),
                                                {
                                                    std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_180 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_52).clone()))
                        })
                    }
                };
            }
        }
    });
    __object
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Loc_27 {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
impl Loc_27 {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32, mut b: i32) {
        field!(this, a).write(a);
        field!(this, b).write(b);
    }
}
impl Destructible for Loc_27 {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~%d%d\n", field!(this, a).read(), field!(this, b).read());
    }
}
libcc2rs::shared_static!(
    pub static mu_45: Value<std_mutex> = {
        let __static: Value<std_mutex> = Rc::new(RefCell::new({
            let __v: Value<std_mutex> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_mutex::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                mu_45.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct OnThread {
    #[offset(0)]
    #[byte_size(8)]
    pub ts: Ptr<CxxVector<std_thread>>,
}
impl OnThread {
    pub fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Self>, h: std_coroutine_handle_void_) {
        let this = this.as_pointer();
        let h: Value<std_coroutine_handle_void_> = Rc::new(RefCell::new(h));
        CxxVector::emplace_back(
            ((field!(this, ts).cloned()).clone()).bind_lvalue(),
            (<RvalueRef<FnPtr<fn()>>>::bind(
                (Rc::new(RefCell::new(lambda!(
                    {
                        let h: Value<std_coroutine_handle_void_> =
                            Rc::new(RefCell::new((*h.borrow()).clone()));
                    },
                    || {
                        {
                            std_coroutine_handle_void_::resume(LvalueRef::bind(h.as_pointer()))
                        };
                    }
                ))))
                .as_pointer(),
            ),),
        );
    }
    pub fn await_resume(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
pub fn hop_46(
    ts: LvalueRef<CxxVector<std_thread>>,
    out: LvalueRef<i32>,
    s: ParameterObject<Vec<i8>>,
) -> Job {
    let s = s.as_pointer();
    let ts = ts.as_pointer();
    let out = out.as_pointer();
    let s = Ptr::alloc(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    let __promise = Ptr::alloc(<Job_promise_type>::default());
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    let __object = { Job_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _owned_s = ::libcc2rs::coroutine::OnDrop::new({
                    let s = s.clone();
                    move || {
                        {
                            let __p = (s).clone();
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                let _ = &ts;
                let _ = &out;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        __promise.delete();
                    }
                });
                {
                    temporary!(__tmp_181: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_53: Ptr<std_suspend_never> = temporary!(
                            __tmp_181 = Rc::new(RefCell::new({
                                Job_promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_53).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_53 = __awaiter_53.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_182: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_53).clone()),
                                                {
                                                    std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_182 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_53).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { let mut n : i32 = 5 ;
;
;
{ temporary!(__tmp_183: Value<OnThread > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_54: Ptr< OnThread >  = temporary!(__tmp_183 = Rc::new(RefCell::new(OnThread { ts : (ts ).clone() , } ))) ;if !(  { OnThread::await_ready ( LvalueRef::bind((__awaiter_54 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_54 = __awaiter_54.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_184: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { OnThread::await_suspend ( LvalueRef::bind((__awaiter_54 ).clone()) ,   { std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_184 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { OnThread::await_resume ( LvalueRef::bind((__awaiter_54 ).clone()) , ) } ) } } ;
{ object!(l, std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(mu_45.with(|v| v.as_pointer()) ))); ;
;
{ let __rhs = {   n + ( (  ( *s.upgrade().deref()  ).len() - 1  ) as i32 )    } ;
out.with_mut(|__v| *__v = *__v + __rhs) } ;
} } ( { Job_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Job_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_185: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_55: Ptr<std_suspend_never> = temporary!(
                            __tmp_185 = Rc::new(RefCell::new({
                                Job_promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_55).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_55 = __awaiter_55.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_186: Value<std_coroutine_handle_Job_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_55).clone()),
                                                {
                                                    std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_186 = Rc::new(RefCell::new(  { std_coroutine_handle_Job_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_55).clone()))
                        })
                    }
                };
            }
        }
    });
    __object
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        exprs_42()
    };
    'loop_: while !((*ready_33.with(Value::clone).borrow()).empty()) {
        let h: Value<std_coroutine_handle_void_> = Rc::new(RefCell::new(
            (*({ (*ready_33.with(Value::clone).borrow()).back() })
                .upgrade()
                .deref())
            .clone(),
        ));
        CxxVector::pop_back((ready_33.with(|v| v.as_pointer())).bind_lvalue());
        {
            std_coroutine_handle_void_::resume(LvalueRef::bind(h.as_pointer()))
        };
    }
    object!(ts, CxxVector<std_thread>, |ts| CxxVector::construct(
        ts.clone(),
        ()
    ));
    let out: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_187: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_187 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            hop_46(
                LvalueRef::bind(ts.as_pointer()),
                LvalueRef::bind(out.as_pointer()),
                ParameterObject::bind(__tmp_187.as_pointer()),
            )
        }
    };
    {
        std_thread::join(LvalueRef::bind({ (*ts.borrow()).element(0_usize) }))
    };
    printf!(b"%d\n", *out.borrow());
    0
}
pub fn count_43(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()
            } == { value.read() }
            {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn current_new_handler_47() -> LvalueRef<FnPtr<fn()>> {
    return LvalueRef::bind(handler_48.with(|v| v.as_pointer()));
}
pub fn get_new_handler_49() -> FnPtr<fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return ({ current_new_handler_47() }).as_pointer().read();
}
libcc2rs::shared_static!(
    static handler_48: Value<FnPtr<fn()>> = Rc::new(RefCell::new(FnPtr::<fn()>::null()));
);
pub fn throwing_allocator_allocate_50(
    self_: LvalueRef<CxxAllocator<std_thread>>,
    mut n: usize,
) -> Ptr<std_thread> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(8usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(8usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_51()
        };
    }
    return <CxxAllocator<std_thread> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn throwing_allocator_allocate_52(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i32>() as u64)
        as usize)
    {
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
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_51()
        };
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_53(
    self_: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
    mut n: usize,
) -> Ptr<std_coroutine_handle_void_> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(8usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(8usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_51()
        };
    }
    return <CxxAllocator<std_coroutine_handle_void_> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn type_info_of_2(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        {
            throwing___throw_bad_typeid_56()
        };
    }
    {
        let mut node: Ptr<Node_54> = (*first_55.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_54 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_55.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_55.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_55.with(Value::clone).borrow(), info));
}
pub fn throwing___throw_length_error_57(mut what: Ptr<i8>) {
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
pub fn throwing___throw_bad_alloc_51() {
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
pub fn throwing_operator_New_58(mut size: usize) -> AnyPtr {
    'loop_: while true {
        let mut p: AnyPtr = if (size >> 47) == 0_usize {
            libcc2rs::c_malloc(if size != 0_usize { size } else { 1_usize })
        } else {
            AnyPtr::default()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: FnPtr<fn()> = { get_new_handler_49() };
        if (handler).is_null() {
            {
                throwing___throw_bad_alloc_51()
            };
        }
        ({ handler.call() });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn throwing___throw_bad_typeid_56() {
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
pub fn throwing___throw_bad_function_call_1() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_function_call as ZeroInitialization>::zero_init());
            std_bad_function_call::constructor_1(__p.clone());
            __p
        },
        "std::bad_function_call",
        [
            ("St17bad_function_call", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn allocator_operator_EqualEqual_59(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn check_memory_of_string_60(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i8>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_51()
        };
    }
}
pub fn throwing_basic_string_construct_44(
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
            throwing___throw_length_error_57(Ptr::<i8>::from_string_literal(
                b"basic_string::_M_create",
            ))
        };
    }
    ({ check_memory_of_string_60(n) });
    __return.write(
        vec![c; (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_54 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_54>,
}
libcc2rs::shared_static!(
    static first_55: Value<Ptr<Node_54>> = Rc::new(RefCell::new(Ptr::<Node_54>::null()));
);
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<FnPtr<fn()>>,), OrphanRuleMarker>
    for std_thread
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<FnPtr<fn()>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            std_thread::constructor_2_1(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<i32>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_thread_id {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_coroutine_handle_void_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_thread::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_coroutine_handle_void_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_Loc_ {}
libcc2rs::foreign_struct!(std_is_array_Loc_);
impl CopyAssignable for std_function_int__int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_V__std_default_delete_V__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_V__std_default_delete_V__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_W__std_default_delete_W__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_W__std_default_delete_W__::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = ready_33.with(|_| ());
    let _ = mu_45.with(|_| ());
}
