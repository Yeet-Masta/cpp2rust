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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Op>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Op>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<Op>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Op>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Op>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<Op>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false__ { type DifferenceType = isize ; type ValueType = (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) ; type Pointer = Ptr< (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) > ; type Reference = LvalueRef<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true__ { type DifferenceType = isize ; type ValueType = (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) ; type Pointer = Ptr< (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) > ; type Reference = LvalueRef<Const<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
pub struct std_plus_void_ {}
impl std_plus_void_ {
    pub fn operator_call_1_long_ref_long_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i64>,
        b: LvalueRef<i64>,
    ) -> i64 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ (a.read()) } + { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_minus_void_ {}
impl std_minus_void_ {
    pub fn operator_call_1_long_ref_long_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i64>,
        b: LvalueRef<i64>,
    ) -> i64 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ (a.read()) } - { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_multiplies_void_ {}
impl std_multiplies_void_ {
    pub fn operator_call_1_long_ref_long_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i64>,
        b: LvalueRef<i64>,
    ) -> i64 {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ (a.read()) } * { (b.read()) });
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
        return libcc2rs::is_lt(
            ({
                StrongOrdering::from(
                    (*a.upgrade().deref()).compare_chars((*b.upgrade().deref()).chars()),
                )
            }),
        );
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
pub struct std___cpp2rust_mapped {}pub fn __cpp2rust_new_node_0 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_1 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_2 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_type_index >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)> >>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<Op>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_4 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)> >>, args: RvalueRef<(Value<Vec<i8>>, Value<Op>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_5 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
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
}pub fn __cpp2rust_new_node_6 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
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
}pub fn __cpp2rust_new_node_7 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>, args: LvalueRef<Const<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_8 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>, args: RvalueRef<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_9(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >,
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
pub fn __cpp2rust_delete_10(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >,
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
pub fn __cpp2rust_delete_11(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >,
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
pub fn __cpp2rust_copied_12(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_13(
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
pub fn __cpp2rust_copied_14(
    __return: Ptr< CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >,
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_15(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_16(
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
pub fn __cpp2rust_same_allocator_17(
    a: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>,
    b: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_18(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_19(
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
pub fn __cpp2rust_takes_memory_20(
    a: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>,
    b: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_21(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_22(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_23(
    allocator: LvalueRef<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >,
    other: LvalueRef<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_24(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_25(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_26(
    allocator: LvalueRef<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >,
    other: LvalueRef<Const<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> >>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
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
pub struct std_invalid_argument {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_invalid_argument {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_invalid_argument>(c"St16invalid_argument"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(
                    std_invalid_argument,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_invalid_argument>() {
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
                .derived_ptr::<std_invalid_argument>(offset_of_field!(
                    std_invalid_argument,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(
                    std_invalid_argument,
                    __base
                ));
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
impl Upcast<std_logic_error> for std_invalid_argument {
    fn upcast(__p: Ptr<std_invalid_argument>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_invalid_argument> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_invalid_argument> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_invalid_argument>(offset_of_field!(std_invalid_argument, __base))
        })
    }
}
impl Upcast<std_exception> for std_invalid_argument {
    fn upcast(__p: Ptr<std_invalid_argument>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_invalid_argument> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_invalid_argument> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(std_invalid_argument, __base))
        })
    }
}
impl Polymorphic for std_invalid_argument {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_invalid_argument>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_invalid_argument {
    fn delete_virtual(__p: Ptr<std_invalid_argument>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_invalid_argument {
    fn destroy_virtual(this: LvalueRef<std_invalid_argument>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_invalid_argument {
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
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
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
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_invalid_argument>>) {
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
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_invalid_argument>) {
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
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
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
libcc2rs::shared_static!(
    static kWords_27: Value<usize> = Rc::new(RefCell::new(
        (if (8_u64 == 0_u64) {
            1_u64
        } else {
            (((8_u64 as u64).wrapping_add(63_u64)) as u64).wrapping_div(64_u64)
        } as usize),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, MoveAssignable)]
#[byte_size(16)]
pub struct std_bitset_8__reference {
    #[offset(0)]
    #[byte_size(8)]
    set_: Ptr<std_bitset_8_>,
    #[offset(8)]
    pos_: usize,
}
impl std_bitset_8__reference {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_bitset_8_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(1)]
    words_: Box<[u64]>,
}
impl std_bitset_8_ {
    pub fn constructor_2(this: Ptr<Self>, mut value: u64) {
        field!(this, words_).write(Box::<[_]>::from([if (8_u64 < 64_u64) {
            (value
                & (((1_u64 << ((8_u64 as u64).wrapping_rem(64_u64))) as u64).wrapping_sub(1_u64)))
        } else {
            value
        }]));
    }
    pub fn to_string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        mut zero: i8,
        mut one: i8,
    ) {
        let this = this.const_cast();
        let str: Value<Vec<i8>> = Rc::new(RefCell::new(
            vec![(zero); (8_u64 as usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        ));
        let _dtor_str = DestroyGuard::new(&str);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (8_u64 as usize)) {
                'for_body: {
                    if ({ std_bitset_8_::__get(LvalueRef::bind(this.clone()), i) }) {
                        (*str.borrow_mut())[(((8_u64 as u64).wrapping_sub(1_u64) as u64)
                            .wrapping_sub((i as u64)))
                            as usize] = one;
                    }
                }
                i.prefix_inc();
            }
        }
        __return.write((*str.borrow_mut()).take_chars());
        return;
    }
    pub fn __get(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.const_cast();
        return ((((array_elem!(this, words_, (pos).wrapping_div(64_usize)).read())
            >> ((pos).wrapping_rem(64_usize)))
            & 1_u64)
            != 0_u64);
    }
}
pub fn operator_shl_28(
    os: LvalueRef<Stream>,
    set: LvalueRef<Const<std_bitset_8_>>,
) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    let set = set.const_cast();
    return LvalueRef::bind({
        let mut __tmp_0 = {
            {
                let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    std_bitset_8_::to_string(
                        LvalueRef::bind((set).clone()),
                        __v.as_pointer(),
                        ('0' as i8),
                        ('1' as i8),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        os.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_0))));
        (os).clone()
    });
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_exception> for std_bad_function_call {
    fn upcast(__p: Ptr<std_bad_function_call>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_function_call> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_function_call> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ))
        })
    }
}
impl Polymorphic for std_bad_function_call {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_function_call>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { #[offset(0)] #[byte_size(8)] callable_ : Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > , }
impl std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ >>, ) { let other = other.const_cast(); field!(this, callable_).write(Ptr::<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>::null() ); if ! ( ( other.with(|__s| __s . callable_ .clone()) ).is_null() ) { let __rhs = ( { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::clone_virtual ( LvalueRef::bind(other.with(|__s| __s . callable_ .clone()) ) , ) } ) ;
field!(this , callable_) .write( __rhs ) ;
} } pub  fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ >, ) { let other = other.as_pointer(); field!(this, callable_).write(other.with(|__s| __s . callable_ .clone()) ); field!(other, callable_) .write( Ptr::<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>::null() ) ;
} pub fn operator_call ( this: LvalueRef<Const<Self>> , __return: Ptr< Vec<i8> > , mut args : AnyPtr , ) { let this = this.const_cast(); if ( this .with(|__s| __s . callable_ .clone()) ).is_null() { ( { throwing___throw_bad_function_call_29 ( ) } ) ;
} ( { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::call_virtual ( LvalueRef::bind(this .with(|__s| __s . callable_ .clone()) ) , __return.clone() , (args ).clone() , ) } ) ;
return ;
;
} pub fn operator_assign_10_class__lambda_at_program_virtual_machine_cpp_160_21__0 ( this: LvalueRef<Self> , f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> >, ) -> LvalueRef<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ > { let this = this.as_pointer(); let f = f.as_pointer(); let mut callable : Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > = ( { std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::make_17_class__lambda_at_program_virtual_machine_cpp_160_21_ ( RvalueRef ::bind ( (f ).clone() ) , ) } ) ;
;
;
{ let __p = this .with(|__s| __s . callable_ .clone()) ; if !__p.is_null() { let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
field!(this , callable_) .write( (callable ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_assign_10_class__lambda_at_program_virtual_machine_cpp_160_21__0_2 ( this: LvalueRef<Self> , f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> >, ) -> LvalueRef<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ > { let this = this.as_pointer(); let f = f.as_pointer(); let mut callable : Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > = ( { std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::make_17_class__lambda_at_program_virtual_machine_cpp_160_21__2 ( RvalueRef ::bind ( (f ).clone() ) , ) } ) ;
;
;
{ let __p = this .with(|__s| __s . callable_ .clone()) ; if !__p.is_null() { let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
field!(this , callable_) .write( (callable ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} fn make_17_class__lambda_at_program_virtual_machine_cpp_160_21_ ( f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> >, ) -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > { let f = f.as_pointer(); ;
;
{ } return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} fn make_17_class__lambda_at_program_virtual_machine_cpp_160_21__2 ( f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> >, ) -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > { let f = f.as_pointer(); ;
;
{ } return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} }
impl Destructible for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . callable_ .clone()) ; if !__p.is_null() { let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} }
impl Default for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { fn default() -> Self { { std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { callable_ : Ptr::<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>::null() , } } } }
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { #[offset(0)] #[byte_size(8)] pub __vptr: VPtr<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable>, }
pub struct std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable { pub __type: TypeInfo, pub __cast:  fn(Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > , ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>, pub __delete:  fn(Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > ), pub __destroy:  fn(Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > ), pub call:  fn(LvalueRef<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>, Ptr< Vec<i8> > ,AnyPtr ) , pub clone:  fn(LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > , pub type_:  fn(LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> LvalueRef<Const<std_type_info >>, }
impl std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { const __VTABLE_0: std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable = std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(c"St24__cpp2rust_callable_baseINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEJPKvEE"),__cast: |__this, __type|  { let __p = __this; if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>() { return Some(Box::new(__p.clone())); } None },__delete: |_| pure_virtual_call(),__destroy: |_| pure_virtual_call(),call: |__this, __a0,__a1,| pure_virtual_call(),clone: |__this, | pure_virtual_call(),type_: |__this, | pure_virtual_call(),}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>, __a0: Ptr< Vec<i8> > ,__a1: AnyPtr ,) { let __f = this.as_pointer().with(|__s| __s.__vptr).get().call; __f(this, __a0,__a1,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > { let __f = this.const_cast().with(|__s| __s.__vptr).get().clone; __f(this, ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> LvalueRef<Const<std_type_info >> { let __f = this.const_cast().with(|__s| __s.__vptr).get().type_; __f(this, ) } }
impl Polymorphic for std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > ) { let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>) { let __p = this.as_pointer(); let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { pub  fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >>, ) { let _a0 = _a0.const_cast(); field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); } }
impl Destructible for std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); }  fn delete_object(this: Ptr<Self>) { Self::delete_virtual(this) } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ , #[offset(8)] #[byte_size(1)] f_ : FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> , }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { const __VTABLE_0: std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable = std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(c"St19__cpp2rust_callableIZN8Registry3regIiZ4mainE3$_0EERS0_T0_EUlPKvE_NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEJS6_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,__a1,|  { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base))), __a0,__a1,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base))), ) },}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>, __a0: Ptr< Vec<i8> > ,__a1: AnyPtr ,) { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,__a1,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::clone_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::type__virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_> for std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ {  fn upcast(__p: Ptr< std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > ) -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_> for std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ {  fn downcast(__p: Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > ) -> Ptr< std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base))) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { pub  fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> >>, ) { let f = f.const_cast(); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .copy_from() ); } pub  fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> >, ) { let f = f.as_pointer(); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); } pub fn call ( this: LvalueRef<Self> , __return: Ptr< Vec<i8> > , mut args : AnyPtr , ) { let this = this.as_pointer(); { ( { ({ ((*this .upgrade().deref()) . f_ ).clone() }) .call ( __return.clone() , (args ).clone() , ) } ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn clone ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > { let this = this.const_cast(); return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} pub fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return LvalueRef ::bind ( (( { type_info_of_30 ( Ptr::<i8 >::from_string_literal(b"ZN8Registry3regIiZ4mainE3$_0EERS_T0_EUlPKvE_" ) , ) } ) ).const_cast() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .copy_from() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ , #[offset(8)] #[byte_size(1)] f_ : FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> , }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { const __VTABLE_0: std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable = std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(c"St19__cpp2rust_callableIZN8Registry3regINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEZ4mainE3$_0EERS0_T0_EUlPKvE_S7_JSC_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,__a1,|  { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base))), __a0,__a1,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base))), ) },}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>, __a0: Ptr< Vec<i8> > ,__a1: AnyPtr ,) { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,__a1,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>>, )  -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::clone_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::type__virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_> for std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 {  fn upcast(__p: Ptr< std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 > ) -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2> for std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ {  fn downcast(__p: Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > ) -> Ptr< std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base))) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { pub  fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> >>, ) { let f = f.const_cast(); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .copy_from() ); } pub  fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> >, ) { let f = f.as_pointer(); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); } pub fn call ( this: LvalueRef<Self> , __return: Ptr< Vec<i8> > , mut args : AnyPtr , ) { let this = this.as_pointer(); { ( { ({ ((*this .upgrade().deref()) . f_ ).clone() }) .call ( __return.clone() , (args ).clone() , ) } ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn clone ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ > { let this = this.const_cast(); return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} pub fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return LvalueRef ::bind ( (( { type_info_of_30 ( Ptr::<i8 >::from_string_literal(b"ZN8Registry3regINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEZ4mainE3$_0EERS_T0_EUlPKvE_" ) , ) } ) ).const_cast() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .copy_from() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_
{}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_ { pub fn key ( value: LvalueRef<Const<(Value<Vec<i8>>, Value<Op>) >>, ) -> LvalueRef<Const<Vec<i8> >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub fn key ( value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> LvalueRef<Const<Vec<i8> >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___
{}
impl std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___ { pub fn key ( value: LvalueRef<Const<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >>, ) -> LvalueRef<Const<std_type_index >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<Op>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<Op>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_9 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<Op>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_10 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_11 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >::default() , } } } }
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<Op>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<Op>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<i8> >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(<Op >::default() ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<Op>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ {  fn upcast(__p: Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > ) -> Ptr< std___cpp2rust_tree_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__> for std___cpp2rust_tree_link {  fn downcast(__p: Ptr< std___cpp2rust_tree_link > ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base))) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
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
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ {  fn upcast(__p: Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > ) -> Ptr< std___cpp2rust_tree_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__> for std___cpp2rust_tree_link {  fn downcast(__p: Ptr< std___cpp2rust_tree_link > ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_type_index >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(((*key.upgrade().deref()) ).clone() ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ >::default() ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(48)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { #[offset(0)] #[byte_size(32)] pub __base : std___cpp2rust_tree_link , #[offset(32)] #[byte_size(16)] pub value : (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) , }
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ {  fn upcast(__p: Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > ) -> Ptr< std___cpp2rust_tree_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____> for std___cpp2rust_tree_link {  fn downcast(__p: Ptr< std___cpp2rust_tree_link > ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base))) } }
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
pub fn __cpp2rust_tree_next_31(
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
pub fn __cpp2rust_tree_previous_32(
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
pub fn __cpp2rust_tree_replace_33(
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
pub fn __cpp2rust_tree_rotate_left_34(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_33((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_35(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_33((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_36(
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
                ({ __cpp2rust_tree_rotate_left_34((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_35((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_35((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_34((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<Op>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<Op>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > { let this = this.as_pointer(); let __rhs = ( { __cpp2rust_tree_next_31 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
let __rhs = ( { __cpp2rust_tree_next_31 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Op>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Op>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<Op>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Op>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Op>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<Op>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > { let this = this.as_pointer(); let __rhs = ( { __cpp2rust_tree_next_31 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
let __rhs = ( { __cpp2rust_tree_next_31 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > { let this = this.as_pointer(); let __rhs = ( { __cpp2rust_tree_next_31 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
let __rhs = ( { __cpp2rust_tree_next_31 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { type DifferenceType = isize ; type ValueType = (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) ; type Pointer = Ptr< (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) > ; type Reference = LvalueRef<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base))) , value) ) ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { type DifferenceType = isize ; type ValueType = (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) ; type Pointer = Ptr< (Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) > ; type Reference = LvalueRef<Const<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_eq_37(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_38(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_39(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_40(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_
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
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<Op>)>,
}
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_12 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__find_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_37 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_1.as_pointer() ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_2: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___enum_Op_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_32 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_36 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_3: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_3, ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_3.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___enum_Op__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___enum_Op__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<Op>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char___enum_Op_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<Op>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __find_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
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
 } }); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_13 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_4 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_39 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_4.as_pointer() ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_5: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_32 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_36 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_6: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_6, ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_6.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __find_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { #[offset(0)] #[byte_size(8)] header_ : Ptr< std___cpp2rust_tree_link > , #[offset(8)] size_ : usize , #[offset(16)] #[byte_size(1)] compare_ : std_less_std_type_index_ , #[offset(17)] #[byte_size(1)] allocator_ : CxxAllocator<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>)> , }
impl std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_type_index_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_14 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn find_55 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { let this = this.const_cast(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__find_81_class_std_type_index ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_type_index >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__lower_bound_79_class_std_type_index ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_7 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_40 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_7.as_pointer() ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_8: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__new_75_struct_std_pair_const_class_std_type_index__class_std_function_class_std_basic_string_char___const_void_ptr____ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<std_type_index >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_32 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_36 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ = ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_9: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_9, ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_9.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__new_75_const_struct_std_pair_const_class_std_type_index__class_std_function_class_std_basic_string_char___const_void_ptr_____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_class_std_type_index ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_type_index >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_class_std_type_index__class_std_function_class_std_basic_string_char___const_void_ptr_____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_type_index__class_std_function_class_std_basic_string_char___const_void_ptr____ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_type_index ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __find_81_class_std_type_index ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__lower_bound_79_class_std_type_index ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_type_index_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___Op__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_map_std_basic_string_char___Op__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_> for std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ {  fn upcast(__p: Ptr< std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___> for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ > ) -> Ptr< std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___>(offset_of_field!(std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___, __base))) } }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<Op > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_11: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_10: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_10 = Rc::new(RefCell::new(((*((*temporary!(__tmp_11, ( { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_11.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::__try_emplace_12_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_12: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_12 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_12.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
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
impl Upcast<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_> for std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ {  fn upcast(__p: Ptr< std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___> for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > ) -> Ptr< std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___>(offset_of_field!(std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___, __base))) } }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_14: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_13: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(((*((*temporary!(__tmp_14, ( { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_14.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub fn at_5 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.const_cast(); let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::find_54 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) )) ;
;
;
if { temporary!(__tmp_15: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_15 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(field_ptr!(this , __base) ) , ) } ) ))); operator_eq_39 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_15.as_pointer() ) , ) } ) } { ( { throwing___throw_out_of_range_41 ( Ptr::<i8 >::from_string_literal(b"map::at" ) , ) } ) ;
} return LvalueRef ::bind ( (( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(position .as_pointer() ) , ) } ) .upgrade().deref() ) ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::__try_emplace_12_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_16: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_16 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_16.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_type_index__std_function_std_basic_string_char___const_void_ptr____value_compare
{
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_type_index_,
}
impl std_map_std_type_index__std_function_std_basic_string_char___const_void_ptr____value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ , }
impl Upcast<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_> for std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ {  fn upcast(__p: Ptr< std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ > ) -> Ptr< std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____> for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ > ) -> Ptr< std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____>(offset_of_field!(std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____, __base))) } }
impl std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<std_type_index >, ) -> LvalueRef<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_18: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_17: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(((*((*temporary!(__tmp_18, ( { std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_18.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_>, Value<bool>) > , key: RvalueRef<std_type_index >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::__try_emplace_12_class_std_type_index ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_class_std_type_index ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_>, Value<bool>) > , key: RvalueRef<std_type_index >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_19: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_19 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__new_75_struct_std___cpp2rust_mapped_class_std_type_index ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_19.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let other = other.const_cast();
        if ({
            std_type_info::operator_eq(
                LvalueRef::bind(this.with(|__s| __s.info_.clone())),
                LvalueRef::bind(other.with(|__s| __s.info_.clone())),
            )
        }) {
            return (*libcc2rs::strong_ordering_equal().upgrade().deref());
        }
        return if ({
            std_type_info::before(
                LvalueRef::bind(this.with(|__s| __s.info_.clone())),
                LvalueRef::bind(other.with(|__s| __s.info_.clone())),
            )
        }) {
            (*libcc2rs::strong_ordering_less().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_greater().upgrade().deref())
        };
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
pub type Op = u8;
pub const Op_Push: Op = 0;
pub const Op_Add: Op = 1;
pub const Op_Sub: Op = 2;
pub const Op_Mul: Op = 3;
pub const Op_Jmp: Op = 4;
pub const Op_Jz: Op = 5;
pub const Op_Load: Op = 6;
pub const Op_Store: Op = 7;
pub const Op_Print: Op = 8;
pub const Op_Call: Op = 9;
pub const Op_Ret: Op = 10;
pub const Op_Halt: Op = 11;
pub fn operator_shl_42(os: LvalueRef<Stream>, mut o: Op) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    return LvalueRef::bind({
        let mut __tmp_20 = {
            ({
                let __idx0 = (o as i32) as usize;
                n_43.with(|rc| rc.borrow()[__idx0].clone())
            })
        };
        let __bytes = (__tmp_20).to_c_u8_bytes();
        os.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        (os).clone()
    });
}
libcc2rs::shared_static!(
    static n_43: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"push"),
        Ptr::<i8>::from_string_literal(b"add"),
        Ptr::<i8>::from_string_literal(b"sub"),
        Ptr::<i8>::from_string_literal(b"mul"),
        Ptr::<i8>::from_string_literal(b"jmp"),
        Ptr::<i8>::from_string_literal(b"jz"),
        Ptr::<i8>::from_string_literal(b"load"),
        Ptr::<i8>::from_string_literal(b"store"),
        Ptr::<i8>::from_string_literal(b"print"),
        Ptr::<i8>::from_string_literal(b"call"),
        Ptr::<i8>::from_string_literal(b"ret"),
        Ptr::<i8>::from_string_literal(b"halt"),
    ])));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Insn {
    #[offset(0)]
    #[byte_size(1)]
    pub op: Op,
    #[offset(4)]
    pub arg: i32,
}
impl Insn {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Insn {
    fn default() -> Self {
        {
            Insn {
                op: <Op>::default(),
                arg: 0,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct VmError {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
    #[offset(40)]
    pc_: usize,
}
impl VmError {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<VmError>(c"7VmError"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<VmError>(offset_of_field!(VmError, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<VmError>() {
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
                .derived_ptr::<VmError>(offset_of_field!(VmError, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<VmError>(offset_of_field!(VmError, __base));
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
impl Upcast<std_runtime_error> for VmError {
    fn upcast(__p: Ptr<VmError>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<VmError> for std_runtime_error {
    fn downcast(__p: Ptr<std_runtime_error>) -> Ptr<VmError> {
        (__p).map_non_null(|__p| __p.derived_ptr::<VmError>(offset_of_field!(VmError, __base)))
    }
}
impl Upcast<std_exception> for VmError {
    fn upcast(__p: Ptr<VmError>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<VmError> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<VmError> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<VmError>(offset_of_field!(VmError, __base))
        })
    }
}
impl Polymorphic for VmError {
    fn dynamic_cast<__D: 'static>(__p: Ptr<VmError>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl VmError {
    fn delete_virtual(__p: Ptr<VmError>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl VmError {
    fn destroy_virtual(this: LvalueRef<VmError>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl VmError {
    pub fn constructor_1(this: Ptr<Self>, m: LvalueRef<Const<Vec<i8>>>, mut pc: usize) {
        let m = m.const_cast();
        {
            temporary!(__tmp_22: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_21: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_21 = Rc::new(RefCell::new({
                        let mut __s = ({
                            let mut r = ({ (*m.upgrade().deref()).clone() });
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b" at "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        });
                        __s.append_chars(
                            (*temporary!(
                                __tmp_22 = Rc::new(RefCell::new(
                                    (pc as u64)
                                        .format_into(&mut std::fmt::NumBuffer::new())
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
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&VmError::__VTABLE_0));
        field!(this, pc_).write(pc);
    }
    pub fn pc(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.pc_);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<VmError>>) {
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
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&VmError::__VTABLE_0));
        field!(this, pc_).write(_a0.with(|__s| __s.pc_));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<VmError>) {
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
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&VmError::__VTABLE_0));
        field!(this, pc_).write({ (*_a0.upgrade().deref()).pc_ });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(136)]
pub struct Vm {
    #[offset(0)]
    #[byte_size(24)]
    st_: CxxVector<i64>,
    #[offset(24)]
    #[byte_size(24)]
    calls_: CxxVector<u64>,
    #[offset(48)]
    #[byte_size(64)]
    #[array_len(8)]
    mem_: Box<[i64]>,
    #[offset(112)]
    #[byte_size(8)]
    out_: Ptr<Stream>,
    #[offset(120)]
    pc_: usize,
    #[offset(128)]
    run_: bool,
}
impl Vm {
    fn pop(this: LvalueRef<Self>) -> i64 {
        let this = this.as_pointer();
        if ((*this.upgrade().deref()).st_).empty() {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<VmError as ZeroInitialization>::zero_init());
                    {
                        temporary!(__tmp_23: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        VmError::constructor_1(
                            __p.clone(),
                            LvalueRef::bind(temporary!(
                                __tmp_23 = Rc::new(RefCell::new({
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"underflow")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            )),
                            this.with(|__s| __s.pc_),
                        )
                    };
                    __p
                },
                "VmError",
                [
                    ("7VmError", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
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
        let mut v: i64 = (({ ((*this.upgrade().deref()).st_).back() }).read());
        CxxVector::pop_back((field_ptr!(this, st_)).bind_lvalue());
        return v;
    }
    fn push(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_pointer();
        CxxVector::push_back((field_ptr!(this, st_)).bind_lvalue(), (a as i64));
    }
    fn jmp(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_pointer();
        field!(this, pc_).write((a as usize));
    }
    fn jz(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_pointer();
        if !(({ Vm::pop(LvalueRef::bind(this.clone())) }) != 0) {
            field!(this, pc_).write((a as usize));
        }
    }
    fn load(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_pointer();
        CxxVector::push_back(
            (field_ptr!(this, st_)).bind_lvalue(),
            (({
                array_at_45(
                    LvalueRef::bind(field_ref!(this, mem_).as_pointer()),
                    (a as usize),
                )
            })
            .as_pointer()
            .read()),
        );
    }
    fn store(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_pointer();
        let __rhs = ({ Vm::pop(LvalueRef::bind(this.clone())) });
        ({
            array_at_45(
                LvalueRef::bind(field_ref!(this, mem_).as_pointer()),
                (a as usize),
            )
        })
        .as_pointer()
        .write(__rhs);
    }
    fn print(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_pointer();
        {
            {
                let mut __tmp_24 = { ({ Vm::pop(LvalueRef::bind(this.clone())) }) };
                this.with(|__s| __s.out_.clone())
                    .with_mut(|__v: &mut Stream| __v.put((__tmp_24)));
            };
            {
                this.with(|__s| __s.out_.clone())
                    .with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
            }
        };
    }
    fn call(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_pointer();
        CxxVector::push_back(
            (field_ptr!(this, calls_)).bind_lvalue(),
            (this.with(|__s| __s.pc_) as u64),
        );
        field!(this, pc_).write((a as usize));
    }
    fn ret(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_pointer();
        let __rhs = ((({ ((*this.upgrade().deref()).calls_).back() }).read()) as usize);
        field!(this, pc_).write(__rhs);
        CxxVector::pop_back((field_ptr!(this, calls_)).bind_lvalue());
    }
    fn halt(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_pointer();
        field!(this, run_).write(false);
    }
    pub fn constructor_1(this: Ptr<Self>, o: LvalueRef<Stream>) {
        let o = o.as_pointer();
        CxxVector::construct((field_ptr!(this, st_)), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, st_)));
            }
        });
        CxxVector::construct((field_ptr!(this, calls_)), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, calls_)));
            }
        });
        field!(this, mem_).write(Box::<[i64]>::from(std::array::from_fn::<_, 8, _>(|_| {
            0_i64
        })));
        field!(this, out_).write((o).clone());
        field!(this, pc_).write(0_usize);
        field!(this, run_).write(true);
    }
    pub fn exec(this: LvalueRef<Self>, p: LvalueRef<Const<CxxVector<Insn>>>) {
        let this = this.as_pointer();
        let p = p.const_cast();
        {
            field!(this, pc_).write(0_usize);
            field!(this, run_).write(true)
        };
        'loop_: while (this.with(|__s| __s.run_))
            && ({ this.with(|__s| __s.pc_) } < { (*p.upgrade().deref()).size() })
        {
            let __decomp_46: Value<Insn> = Rc::new(RefCell::new(
                (*{
                    let mut __tmp_25 = { field!(this, pc_).with_mut(|__v| __v.postfix_inc()) };
                    ({ (*p.upgrade().deref()).element((__tmp_25)) })
                }
                .upgrade()
                .deref()),
            ));
            ({
                (elem!(
                    table__44.with(|v| v.decay()),
                    ({ (*__decomp_46.borrow()).op } as usize)
                )
                .read())
                .call(LvalueRef::bind((this).clone()), {
                    (*__decomp_46.borrow()).arg
                })
            });
        }
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Vm>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            (field_ptr!(this, st_)),
            ((field_ptr!(_a0, st_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, st_)));
            }
        });
        CxxVector::construct(
            (field_ptr!(this, calls_)),
            ((field_ptr!(_a0, calls_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, calls_)));
            }
        });
        {
            (field_ptr!(this, mem_))
                .write((0..8).map(|_| ZeroInitialization::zero_init()).collect());
            let __p: Ptr<i64> = (field_ptr!(this, mem_)).decay();
            for __i in 0..8 {
                Constructor::construct(
                    __p.offset(__i),
                    ((field_ref!(_a0, mem_).decay()).offset(__i).bind_rvalue(),),
                );
            }
        };
        field!(this, out_).write(({ (*_a0.upgrade().deref()).out_.clone() }).clone());
        field!(this, pc_).write({ (*_a0.upgrade().deref()).pc_ });
        field!(this, run_).write({ (*_a0.upgrade().deref()).run_ });
    }
    fn bin_2_struct_std_plus_void_(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_pointer();
        let b: Value<i64> = Rc::new(RefCell::new(({ Vm::pop(LvalueRef::bind(this.clone())) })));
        let a: Value<i64> = Rc::new(RefCell::new(({ Vm::pop(LvalueRef::bind(this.clone())) })));
        {
            temporary!(__tmp_26: Value<std_plus_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back(
                (field_ptr!(this, st_)).bind_lvalue(),
                ({
                    std_plus_void_::operator_call_1_long_ref_long_ref(
                        LvalueRef::bind(temporary!(
                            __tmp_26 = Rc::new(RefCell::new(<std_plus_void_>::default()))
                        )),
                        LvalueRef::bind(a.as_pointer()),
                        LvalueRef::bind(b.as_pointer()),
                    )
                }),
            )
        };
    }
    fn bin_2_struct_std_minus_void_(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_pointer();
        let b: Value<i64> = Rc::new(RefCell::new(({ Vm::pop(LvalueRef::bind(this.clone())) })));
        let a: Value<i64> = Rc::new(RefCell::new(({ Vm::pop(LvalueRef::bind(this.clone())) })));
        {
            temporary!(__tmp_27: Value<std_minus_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back(
                (field_ptr!(this, st_)).bind_lvalue(),
                ({
                    std_minus_void_::operator_call_1_long_ref_long_ref(
                        LvalueRef::bind(temporary!(
                            __tmp_27 = Rc::new(RefCell::new(<std_minus_void_>::default()))
                        )),
                        LvalueRef::bind(a.as_pointer()),
                        LvalueRef::bind(b.as_pointer()),
                    )
                }),
            )
        };
    }
    fn bin_2_struct_std_multiplies_void_(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_pointer();
        let b: Value<i64> = Rc::new(RefCell::new(({ Vm::pop(LvalueRef::bind(this.clone())) })));
        let a: Value<i64> = Rc::new(RefCell::new(({ Vm::pop(LvalueRef::bind(this.clone())) })));
        {
            temporary!(__tmp_28: Value<std_multiplies_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back(
                (field_ptr!(this, st_)).bind_lvalue(),
                ({
                    std_multiplies_void_::operator_call_1_long_ref_long_ref(
                        LvalueRef::bind(temporary!(
                            __tmp_28 = Rc::new(RefCell::new(<std_multiplies_void_>::default()))
                        )),
                        LvalueRef::bind(a.as_pointer()),
                        LvalueRef::bind(b.as_pointer()),
                    )
                }),
            )
        };
    }
}
libcc2rs::shared_static!(
    static table__44: Value<Box<[MemberFunctionPointer<FnPtr<fn(LvalueRef<Vm>, i32)>>]>> =
        Rc::new(RefCell::new(Box::<
            [MemberFunctionPointer<FnPtr<fn(LvalueRef<Vm>, i32)>>],
        >::from(
            ([
                MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::push)),
                MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(
                    Vm::bin_2_struct_std_plus_void_,
                )),
                MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(
                    Vm::bin_2_struct_std_minus_void_,
                )),
                MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(
                    Vm::bin_2_struct_std_multiplies_void_,
                )),
                MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::jmp)),
                MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::jz)),
                MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::load)),
                MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::store)),
                MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::print)),
                MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::call)),
                MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::ret)),
                MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Vm>, i32)>::new(Vm::halt)),
            ]),
        )));
);
pub fn assemble_47(__return: Ptr<CxxVector<Insn>>, in_: LvalueRef<Stream>) {
    let in_ = in_.as_pointer();
    object!(ops, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::constructor_1());
    {
        let mut i: i32 = 0;
        'loop_: while (i <= (Op_Halt as i32)) {
            'for_body: {
                let os: Value<Stream> =
                    Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
                let _dtor_os = DestroyGuard::new(&os);
                operator_shl_42(LvalueRef::bind(os.as_pointer()), ((i) as Op));
                {
                    temporary!(__tmp_29: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    (( { temporary!(__tmp_29 = Rc::new(RefCell::new(bytes_to_string(((*os.borrow()) ).contents().to_vec()) ))); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ :: operator_index_4 ( LvalueRef::bind(ops .as_pointer() ) , RvalueRef ::bind ( __tmp_29.as_pointer() ) , ) } ) ).as_pointer() .write( ( ( i ) as Op ) )
                };
            }
            i.prefix_inc();
        }
    }
    object!(labels, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_1());
    object!(mut fix, (CxxVector<(Value<u64>, Value<Vec<i8>>)>), |fix| {
        CxxVector::construct((fix), ())
    });
    object!(p, (CxxVector<Insn>), |p| CxxVector::construct(
        (p.clone()),
        ()
    ));
    let line: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_line = DestroyGuard::new(&line);
    let mut no: i32 = 0;
    'loop_: while !(*{
        in_.with_mut(|__v: &mut Stream| __v.get_line((&mut (*line.borrow_mut())), b'\n'));
        (in_).clone()
    }
    .upgrade()
    .deref())
    .is_failed()
    {
        no.prefix_inc();
        {
            let mut c: usize = (*line.borrow()).find_chars(&[(';' as i8)], (0_usize));
            if (c != usize::MAX) {
                ({
                    throwing_basic_string_erase_48(
                        LvalueRef::bind(line.as_pointer()),
                        c,
                        usize::MAX,
                    )
                });
            }
        }
        let ls: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(
            string_bytes((&(*line.borrow()))),
            (Stream::IN) | Stream::IN,
        )));
        let _dtor_ls = DestroyGuard::new(&ls);
        let w: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_w = DestroyGuard::new(&w);
        if (*{
            (*ls.borrow_mut()).extract_string((&mut (*w.borrow_mut())));
            ls.as_pointer()
        }
        .upgrade()
        .deref())
        .is_failed()
        {
            continue 'loop_;
        }
        if ((({
            let __n = (*w.borrow()).len() - 2;
            w.decay().offset((__n) as isize)
        }
        .read()) as i32)
            == ((':' as i8) as i32))
        {
            {
                temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __rhs = (((*p.borrow()).size()) as i32);
                (( { temporary!(__tmp_30, ( { throwing_basic_string_substr_49 ( __tmp_30.as_pointer() , LvalueRef ::bind ( w .as_pointer() ) , 0_usize , { ( (((*w.borrow()) ).len() - 1) ) . wrapping_sub ( 1_usize )  } , ) } ) ); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ :: operator_index_4 ( LvalueRef::bind(labels .as_pointer() ) , RvalueRef ::bind ( __tmp_30.as_pointer() ) , ) } ) ).as_pointer() .write( __rhs )
            };
            continue 'loop_;
        }
        let it : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::find_54 ( LvalueRef::bind(field_ptr!(ops .as_pointer() , __base) ) , LvalueRef ::bind ( w .as_pointer() ) , ) } ) )) ;
        if {
            temporary!(__tmp_31: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_31 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::end_21 ( LvalueRef::bind(field_ptr!(ops .as_pointer() , __base) ) , )
                        })
                    ))
                );
                operator_eq_37(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_31.as_pointer()),
                )
            })
        } {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_invalid_argument as ZeroInitialization>::zero_init());
                    {
                        temporary!(__tmp_33: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_32: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        std_invalid_argument::constructor_1(
                            __p.clone(),
                            LvalueRef::bind(temporary!(
                                __tmp_32 = Rc::new(RefCell::new({
                                    let mut __s = ({
                                        let mut __tmp2 = ({
                                            let mut __s =
                                                (Ptr::<i8>::from_string_literal(b"line "))
                                                    .to_c_bytes();
                                            __s.extend_from_slice(
                                                (&(*temporary!(
                                                    __tmp_33 = Rc::new(RefCell::new(
                                                        (no).format_into(
                                                            &mut std::fmt::NumBuffer::new()
                                                        )
                                                        .bytes()
                                                        .map(|__b| __b as i8)
                                                        .chain([0])
                                                        .collect::<Vec<_>>()
                                                    ))
                                                )
                                                .upgrade()
                                                .deref())),
                                            );
                                            __s
                                        });
                                        __tmp2.pop();
                                        (Ptr::<i8>::from_string_literal(b": "))
                                            .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                        __tmp2.push(0);
                                        __tmp2
                                    });
                                    __s.append_chars((*w.borrow()).chars());
                                    __s
                                }))
                            )),
                        )
                    };
                    __p
                },
                "std::invalid_argument",
                [
                    ("St16invalid_argument", |__p| Box::new(__p)),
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
        let mut in_ : Insn = Insn { op : (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref() ) ).1.borrow()) , arg : 0 , } ;
        {
            let a: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
            let _dtor_a = DestroyGuard::new(&a);
            if !(*{
                (*ls.borrow_mut()).extract_string((&mut (*a.borrow_mut())));
                ls.as_pointer()
            }
            .upgrade()
            .deref())
            .is_failed()
            {
                let used: Value<usize> = Rc::new(RefCell::new(0_usize));
                match ::libcc2rs::catch::<()>(&["St16invalid_argument"], || {
                    in_.arg =
                        ({ stoi_50(LvalueRef::bind(a.as_pointer()), (used.as_pointer()), 0) });
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) =
                            __caught.get::<Ptr<std_invalid_argument>>("St16invalid_argument")
                        {
                            CxxVector::emplace_back(
                                (&mut fix),
                                (
                                    <RvalueRef<u64>>::bind(
                                        ({
                                            Rc::new(RefCell::new((((*p.borrow()).size()) as u64)))
                                        })
                                        .as_pointer(),
                                    ),
                                    <LvalueRef<Vec<i8>>>::bind(a.as_pointer()),
                                ),
                            );
                        } else {
                            unreachable!()
                        }
                    }
                    _ => unreachable!(),
                };
            }
        }
        CxxVector::push_back((p.as_pointer()).bind_lvalue(), (in_));
    }
    {
        let __begin1: Value<RandomAccessIterator<(Value<u64>, Value<Vec<i8>>)>> =
            Rc::new(RefCell::new((fix).begin()));
        let __end1: Value<RandomAccessIterator<(Value<u64>, Value<Vec<i8>>)>> =
            Rc::new(RefCell::new((fix).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let __decomp_51: Ptr<(Value<u64>, Value<Vec<i8>>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            let i: Ptr<u64> = ({
                (*__decomp_51.upgrade().deref())
                    .get_value::<0>()
                    .as_pointer()
            });
            let l: Ptr<Vec<i8>> = ({
                (*__decomp_51.upgrade().deref())
                    .get_value::<1>()
                    .as_pointer()
            });
            let __rhs = ((( { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::at_5 ( LvalueRef::bind(labels .as_pointer() ) , LvalueRef ::bind ( (l ).clone() ) , ) } ) ).as_pointer().read()) ;
            field!(({ (*p.borrow()).element(((i.read()) as usize)) }), arg).write(__rhs);
        }
    }
    CxxVector::construct((__return.clone()), ((p.as_pointer()).bind_rvalue(),));
    return;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Registry { #[offset(0)] #[byte_size(24)] f_ : std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ , }
impl Registry {
    pub fn constructor_1(this: Ptr<Self>) {
        std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_1(field_ptr!(this, f_)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Registry>>) {
        let _a0 = _a0.const_cast();
        std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_3(field_ptr!(this, f_), LvalueRef::bind(field_ptr!(_a0 , f_) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Registry>) {
        let _a0 = _a0.as_pointer();
        std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_4(field_ptr!(this, f_), RvalueRef::bind(field_ptr!(_a0 , f_) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
            }
        });
    }
    pub fn reg_1_int_class__lambda_at_program_virtual_machine_cpp_231_14_(
        this: LvalueRef<Self>,
        f: FnPtr<fn(Ptr<Vec<i8>>, i32)>,
    ) -> LvalueRef<Registry> {
        let this = this.as_pointer();
        let f: Value<FnPtr<fn(Ptr<Vec<i8>>, i32)>> = Rc::new(RefCell::new(f));
        {
            temporary!(__tmp_34: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_35: Value<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_35 = Rc::new(RefCell::new(lambda!(
                        {
                            let f: Value<FnPtr<fn(Ptr<Vec<i8>>, i32)>> =
                                Rc::new(RefCell::new((*f.borrow()).copy_from()));
                        },
                        |__return: Ptr<Vec<i8>>, mut p: AnyPtr| {
                            ({
                                (*f.borrow())
                                    .call(__return.clone(), (p.reinterpret_cast::<i32>().read()))
                            });
                            return;
                        }
                    )))
                );
                std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_assign_10_class__lambda_at_program_virtual_machine_cpp_160_21__0 ( LvalueRef::bind((( { temporary!(__tmp_34, std_type_index::constructor_1(__tmp_34.as_pointer(), LvalueRef::bind((( { type_info_of_30 ( Ptr::<i8 >::from_string_literal(b"i" ) , ) } ) ).const_cast() )) ); std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ :: operator_index_4 ( LvalueRef::bind(field_ptr!(this , f_) ) , RvalueRef ::bind ( __tmp_34.as_pointer() ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( __tmp_35.as_pointer() ) , )
            })
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn reg_1_class_std_basic_string_char__class__lambda_at_program_virtual_machine_cpp_233_24_(
        this: LvalueRef<Self>,
        f: FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>,
    ) -> LvalueRef<Registry> {
        let this = this.as_pointer();
        let f: Value<FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>> = Rc::new(RefCell::new(f));
        {
            temporary!(__tmp_36: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_37: Value<FnPtr<fn(Ptr< Vec<i8> > ,AnyPtr ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_37 = Rc::new(RefCell::new(lambda!(
                        {
                            let f: Value<FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>> =
                                Rc::new(RefCell::new((*f.borrow()).copy_from()));
                        },
                        |__return: Ptr<Vec<i8>>, mut p: AnyPtr| {
                            ({
                                (*f.borrow()).call(
                                    __return.clone(),
                                    LvalueRef::bind(p.reinterpret_cast::<Vec<i8>>()),
                                )
                            });
                            return;
                        }
                    )))
                );
                std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_assign_10_class__lambda_at_program_virtual_machine_cpp_160_21__0_2 ( LvalueRef::bind((( { temporary!(__tmp_36, std_type_index::constructor_1(__tmp_36.as_pointer(), LvalueRef::bind((( { type_info_of_30 ( Ptr::<i8 >::from_string_literal(b"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" ) , ) } ) ).const_cast() )) ); std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ :: operator_index_4 ( LvalueRef::bind(field_ptr!(this , f_) ) , RvalueRef ::bind ( __tmp_36.as_pointer() ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( __tmp_37.as_pointer() ) , )
            })
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn show_2_int(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        t: LvalueRef<Const<i32>>,
    ) {
        let this = this.const_cast();
        let t = t.const_cast();
        let it : Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new({ temporary!(__tmp_38: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_38, std_type_index::constructor_1(__tmp_38.as_pointer(), LvalueRef::bind((( { type_info_of_30 ( Ptr::<i8 >::from_string_literal(b"i" ) , ) } ) ).const_cast() )) ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::find_55 ( LvalueRef::bind(field_ptr!(field_ptr!(this , f_) , __base) ) , LvalueRef ::bind ( __tmp_38.as_pointer() ) , ) } ) } )) ;
        if {
            temporary!(__tmp_39: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_39 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_22 ( LvalueRef::bind(field_ptr!(field_ptr!(this , f_) , __base) ) , )
                        })
                    ))
                );
                operator_eq_38(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_39.as_pointer()),
                )
            })
        } {
            (__return.clone()).write({
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"?")).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
        } else {
            std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_call ( LvalueRef::bind({ (( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref() ) ).1 .as_pointer()  }) , __return.clone() , (( t ) ).to_any() , ) ;
        };
        return;
    }
    pub fn show_2_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        t: LvalueRef<Const<Vec<i8>>>,
    ) {
        let this = this.const_cast();
        let t = t.const_cast();
        let it : Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new({ temporary!(__tmp_40: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_40, std_type_index::constructor_1(__tmp_40.as_pointer(), LvalueRef::bind((( { type_info_of_30 ( Ptr::<i8 >::from_string_literal(b"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" ) , ) } ) ).const_cast() )) ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::find_55 ( LvalueRef::bind(field_ptr!(field_ptr!(this , f_) , __base) ) , LvalueRef ::bind ( __tmp_40.as_pointer() ) , ) } ) } )) ;
        if {
            temporary!(__tmp_41: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_41 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_22 ( LvalueRef::bind(field_ptr!(field_ptr!(this , f_) , __base) ) , )
                        })
                    ))
                );
                operator_eq_38(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_41.as_pointer()),
                )
            })
        } {
            (__return.clone()).write({
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"?")).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
        } else {
            std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_call ( LvalueRef::bind({ (( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref() ) ).1 .as_pointer()  }) , __return.clone() , (( t ) ).to_any() , ) ;
        };
        return;
    }
    pub fn show_2_double(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<Vec<i8>>,
        t: LvalueRef<Const<f64>>,
    ) {
        let this = this.const_cast();
        let t = t.const_cast();
        let it : Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new({ temporary!(__tmp_42: Value<std_type_index > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_42, std_type_index::constructor_1(__tmp_42.as_pointer(), LvalueRef::bind((( { type_info_of_30 ( Ptr::<i8 >::from_string_literal(b"d" ) , ) } ) ).const_cast() )) ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::find_55 ( LvalueRef::bind(field_ptr!(field_ptr!(this , f_) , __base) ) , LvalueRef ::bind ( __tmp_42.as_pointer() ) , ) } ) } )) ;
        if {
            temporary!(__tmp_43: Value<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_43 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_22 ( LvalueRef::bind(field_ptr!(field_ptr!(this , f_) , __base) ) , )
                        })
                    ))
                );
                operator_eq_38(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_43.as_pointer()),
                )
            })
        } {
            (__return.clone()).write({
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"?")).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
        } else {
            std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_call ( LvalueRef::bind({ (( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref() ) ).1 .as_pointer()  }) , __return.clone() , (( t ) ).to_any() , ) ;
        };
        return;
    }
}
pub fn crc_52(s: LvalueRef<Const<Vec<i8>>>) -> u32 {
    let s = s.const_cast();
    let mut c: u32 = !0_u32;
    {
        let __begin1: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec((s.decay()))));
        let __end1: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((s.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut ch: u8 =
                (((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .const_cast()
                    .read()) as u8);
            c = ((elem!(
                t_53.with(|v| v.decay()),
                (((c ^ (ch as u32)) & 255_u32) as usize)
            )
            .read())
                ^ (c >> 8));
        }
    }
    return !c;
}
libcc2rs::shared_static!(
    static t_53: Value<Box<[u32]>> = Rc::new(RefCell::new({
        let __v: Value<Box<[u32]>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            ({
                (FnPtr::<fn(Ptr<Box<[u32]>>)>::new(|__return: Ptr<Box<[u32]>>| {
                    let a: Value<Box<[u32]>> =
                        Rc::new(RefCell::new(Box::<[u32]>::from(std::array::from_fn::<
                            _,
                            256,
                            _,
                        >(
                            |_| 0_u32
                        ))));
                    {
                        let mut i: u32 = 0_u32;
                        'loop_: while (i < 256_u32) {
                            'for_body: {
                                let mut c: u32 = i;
                                {
                                    let mut k: i32 = 0;
                                    'loop_: while (k < 8) {
                                        'for_body: {
                                            c = if ((c & 1_u32) != 0) {
                                                (3988292384_u32 ^ (c >> 1))
                                            } else {
                                                (c >> 1)
                                            };
                                        }
                                        k.prefix_inc();
                                    }
                                }
                                (*a.borrow_mut())[(i as usize)] = c;
                            }
                            i.prefix_inc();
                        }
                    }
                    {
                        (__return.clone())
                            .write((0..256).map(|_| ZeroInitialization::zero_init()).collect());
                        let __p: Ptr<u32> = (__return.clone()).decay();
                        for __i in 0..256 {
                            Constructor::construct(
                                __p.offset(__i),
                                ((a.decay()).offset(__i).bind_rvalue(),),
                            );
                        }
                    };
                    return;
                }))
                .clone()
            })
            .call(__v.as_pointer())
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let src: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_44: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(__tmp_44 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"\n  push 5\n  store 0        ; n\n  push 1\n  store 1\nloop: \n  load 0\n  jz done\n  load 1\n  load 0\n  mul\n  store 1\n  load 0\n  push 0x1\n  sub\n  store 0\n  jmp loop\ndone:\n  load 1\n  print\n  call f\n  halt\nf:\n  push 7\n  print\n  ret\n" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))) ).with_mut(|__b0| Stream::from_bytes( string_bytes(&std::mem::replace(__b0, vec![0])), (Stream::IN ) | Stream::IN, ))
    }));
    let _dtor_src = DestroyGuard::new(&src);
    object!(p, (CxxVector<Insn>), |p| ({
        assemble_47(p.clone(), LvalueRef::bind(src.as_pointer()))
    }));
    let out: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
    let _dtor_out = DestroyGuard::new(&out);
    object!(vm, Vm::constructor_1(LvalueRef::bind(out.as_pointer())));
    ({
        Vm::exec(
            LvalueRef::bind(vm.as_pointer()),
            LvalueRef::bind(p.as_pointer()),
        )
    });
    match (({
        operator_shl_42(
            LvalueRef::bind(
                ({
                    operator_shl_42(
                        LvalueRef::bind({
                            match (
                                {
                                    {
                                        let mut __tmp_47 = { (((*p.borrow()).size()) as u64) };
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put((__tmp_47)));
                                    };
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                        libcc2rs::cout()
                                    }
                                },
                                { bytes_to_string((*out.borrow()).contents().to_vec()) },
                            ) {
                                (__tmp_46, mut __tmp_48) => {
                                    __tmp_46.with_mut(|__v: &mut Stream| {
                                        __v.put_str(&string_bytes((&__tmp_48)))
                                    });
                                    (__tmp_46).clone()
                                }
                            }
                        }),
                        ({ (*p.borrow()).element((0_usize)) }).with(|__s| __s.op),
                    )
                })
                .as_pointer(),
            ),
            ({ (*p.borrow()).back() }).with(|__s| __s.op),
        )
    })
    .as_pointer(),)
    {
        (__tmp_45,) => {
            __tmp_45.with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    match ::libcc2rs::catch::<()>(&["7VmError"], || {
        {
            temporary!(__tmp_49: Value<CxxVector<Insn> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_49,
                    CxxVector::construct(
                        (__tmp_49.as_pointer()),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([Insn {
                                op: Op_Add,
                                arg: 0,
                            },]))))
                            .decay()),
                            1
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),)
                    )
                );
                Vm::exec(
                    LvalueRef::bind(vm.as_pointer()),
                    LvalueRef::bind(__tmp_49.as_pointer()),
                )
            })
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<VmError>>("7VmError") {
                let e: Ptr<VmError> = (__thrown).clone();
                {
                    match (
                        {
                            {
                                let mut __tmp_51 = {
                                    ({
                                        std_runtime_error::what_virtual(LvalueRef::bind(
                                            field_ptr!(e, __base),
                                        ))
                                    })
                                };
                                let __bytes = (__tmp_51).to_c_u8_bytes();
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                libcc2rs::cout()
                            }
                        },
                        { (({ VmError::pc(LvalueRef::bind((e).clone())) }) as u64) },
                    ) {
                        (__tmp_50, mut __tmp_52) => {
                            __tmp_50.with_mut(|__v: &mut Stream| __v.put((__tmp_52)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St9exception"], || {
        let bad: Value<Stream> = Rc::new(RefCell::new({
            temporary!(__tmp_53: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (temporary!(
                __tmp_53 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"push 1\nfoo")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            ))
            .with_mut(|__b0| {
                Stream::from_bytes(
                    string_bytes(&std::mem::replace(__b0, vec![0])),
                    (Stream::IN) | Stream::IN,
                )
            })
        }));
        let _dtor_bad = DestroyGuard::new(&bad);
        {
            temporary!(__tmp_54: Value<CxxVector<Insn> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_54,
                    ({ assemble_47(__tmp_54.as_pointer(), LvalueRef::bind(bad.as_pointer()),) })
                );
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                {
                    {
                        let mut __tmp_55 =
                            { ({ std_exception::what_virtual(LvalueRef::bind((e).clone())) }) };
                        let __bytes = (__tmp_55).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(r, Registry::constructor_1());
    ({
        Registry::reg_1_class_std_basic_string_char__class__lambda_at_program_virtual_machine_cpp_233_24_ ( LvalueRef::bind((( { Registry::reg_1_int_class__lambda_at_program_virtual_machine_cpp_231_14_ ( LvalueRef::bind(r .as_pointer() ) , { FnPtr::<fn(Ptr< Vec<i8> > ,i32 ,)>::new ( | __return: Ptr< Vec<i8> > , mut i : i32 , | { { __return .write ( { temporary!(__tmp_56: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = (Ptr::<i8 >::from_string_literal(b"int " ) ).to_c_bytes(); __s.extend_from_slice((&(*temporary!(__tmp_56 = Rc::new(RefCell::new((i ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()) )); __s} } ) ;
return ;
;
} } )  } , ) } ) ).as_pointer() ) , { FnPtr::<fn(Ptr< Vec<i8> > ,LvalueRef<Const<Vec<i8> >>,)>::new ( | __return: Ptr< Vec<i8> > , s: LvalueRef<Const<Vec<i8> >>, | { { let s = s.const_cast(); __return .write ( {let mut __s = ({let mut __s = vec![(( '\"' as i8 ) )]; __s.extend_from_slice((&(*s.upgrade().deref()) )); __s} ); __s.append_chars(&[(( '\"' as i8 ) )]); __s} ) ;
return ;
;
} } )  } , )
    });
    {
        temporary!(__tmp_60: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_62: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_64: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_59 = {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                ({
                                    temporary!(__tmp_60 = Rc::new(RefCell::new(4)));
                                    Registry::show_2_int(
                                        LvalueRef::bind(r.as_pointer()),
                                        __v.as_pointer(),
                                        LvalueRef::bind(__tmp_60.as_pointer()),
                                    )
                                });
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        };
                        libcc2rs::cout()
                            .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_59))));
                        libcc2rs::cout()
                    },
                    {
                        {
                            let __v: Value<Vec<i8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            ({
                                temporary!(
                                    __tmp_62 = Rc::new(RefCell::new({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"s")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    }))
                                );
                                Registry::show_2_class_std_basic_string_char_(
                                    LvalueRef::bind(r.as_pointer()),
                                    __v.as_pointer(),
                                    LvalueRef::bind(__tmp_62.as_pointer()),
                                )
                            });
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    },
                ) {
                    (__tmp_58, mut __tmp_61) => {
                        __tmp_58
                            .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_61))));
                        (__tmp_58).clone()
                    }
                },
                {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({
                            temporary!(__tmp_64 = Rc::new(RefCell::new(2_f64)));
                            Registry::show_2_double(
                                LvalueRef::bind(r.as_pointer()),
                                __v.as_pointer(),
                                LvalueRef::bind(__tmp_64.as_pointer()),
                            )
                        });
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                },
            ) {
                (__tmp_57, mut __tmp_63) => {
                    __tmp_57.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_63))));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    {
        temporary!(__tmp_72: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_73: Value<std_bitset_8_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (({
            let _os: Ptr<Stream> = {
                {
                    match (
                        match (
                            match (
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.with_flags(Stream::HEX, Stream::BASEFIELD)
                                    });
                                    libcc2rs::cout()
                                },
                                { SetWidth((8)) },
                            ) {
                                (__tmp_68, mut __tmp_69) => {
                                    __tmp_68.with_mut(|__v: &mut Stream| __v.put((__tmp_69)));
                                    (__tmp_68).clone()
                                }
                            },
                            { SetFill(('0' as i8)) },
                        ) {
                            (__tmp_67, mut __tmp_70) => {
                                __tmp_67.with_mut(|__v: &mut Stream| __v.put((__tmp_70)));
                                (__tmp_67).clone()
                            }
                        },
                        {
                            ({
                                temporary!(
                                    __tmp_72 = Rc::new(RefCell::new({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"123456789"))
                                                .to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    }))
                                );
                                crc_52(LvalueRef::bind(__tmp_72.as_pointer()))
                            })
                        },
                    ) {
                        (__tmp_66, mut __tmp_71) => {
                            __tmp_66.with_mut(|__v: &mut Stream| __v.put((__tmp_71)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.with_flags(Stream::DEC, Stream::BASEFIELD)
                        });
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                    libcc2rs::cout()
                }
            };
            temporary!(
                __tmp_73,
                std_bitset_8_::constructor_2(__tmp_73.as_pointer(), 165_u64)
            );
            operator_shl_28(LvalueRef::bind(_os), LvalueRef::bind(__tmp_73.as_pointer()))
        })
        .as_pointer(),)
        {
            (__tmp_65,) => {
                __tmp_65.with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    0
}
pub fn array_at_45(self_: LvalueRef<Box<[i64]>>, mut n: usize) -> LvalueRef<i64> {
    let self_ = self_.as_pointer();
    if (n >= (8_u64 as usize)) {
        ({ throwing___throw_out_of_range_41(Ptr::<i8>::from_string_literal(b"array::at")) });
    }
    return LvalueRef::bind(self_.decay().offset(n));
}
pub fn type_info_of_30(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        ({ throwing___throw_bad_typeid_56() });
    }
    {
        let mut node: Ptr<Node_54> = (*first_55.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_54 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_55.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_55.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_55.with(Value::clone).borrow()), info));
}
pub fn throwing___throw_invalid_argument_57(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_invalid_argument as ZeroInitialization>::zero_init());
            std_invalid_argument::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::invalid_argument",
        [
            ("St16invalid_argument", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn throwing___throw_out_of_range_41(mut what: Ptr<i8>) {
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
pub fn throwing___throw_bad_function_call_29() {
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
pub fn stoi_50(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>, mut base: i32) -> i32 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = (string.decay());
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = (libcc2rs::cpp2rust_errno().read());
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: i64 = libcc2rs::c_strtol(((begin).clone()), (after.as_pointer()), (base));
    if ({ (*after.borrow()).clone() } == { (begin).clone() }) {
        ({ throwing___throw_invalid_argument_57(Ptr::<i8>::from_string_literal(b"stoi")) });
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) || (value != ((value as i32) as i64)) {
        ({ throwing___throw_out_of_range_41(Ptr::<i8>::from_string_literal(b"stoi")) });
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ ((((*after.borrow()).clone() - (begin).clone()) as i64) as usize) });
    }
    return (value as i32);
}
pub fn check_position_58(self_: LvalueRef<Const<Vec<i8>>>, mut pos: usize, mut name: Ptr<i8>) {
    let self_ = self_.const_cast();
    if ({ pos } > { ((*self_.upgrade().deref()).len() - 1) }) {
        {
            temporary!(__tmp_75: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_76: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_74: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                throwing___throw_out_of_range_41(
                    (temporary!(
                        __tmp_74 = Rc::new(RefCell::new(
                            ({
                                let mut __tmp2 = ({
                                    let mut __s = ({
                                        let mut __tmp2 = ({
                                            let mut __s = ({
                                                let mut __tmp2 = ({
                                                    let mut __tmp2 = ({
                                                        let mut __bytes =
                                                            (Ptr::<i8>::from_string_literal(
                                                                b"basic_string::",
                                                            ))
                                                            .to_c_bytes();
                                                        __bytes.push(0);
                                                        __bytes
                                                    });
                                                    __tmp2.pop();
                                                    (name).with_c_str(|__s| {
                                                        __tmp2.extend_from_slice(__s)
                                                    });
                                                    __tmp2.push(0);
                                                    __tmp2
                                                });
                                                __tmp2.pop();
                                                (Ptr::<i8>::from_string_literal(
                                                    b": __pos (which is ",
                                                ))
                                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                                __tmp2.push(0);
                                                __tmp2
                                            });
                                            __s.append_chars(
                                                (*temporary!(
                                                    __tmp_75 = Rc::new(RefCell::new(
                                                        (pos as u64)
                                                            .format_into(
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
                                        });
                                        __tmp2.pop();
                                        (Ptr::<i8>::from_string_literal(
                                            b") > this->size() (which is ",
                                        ))
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                        __tmp2.push(0);
                                        __tmp2
                                    });
                                    __s.append_chars(
                                        (*temporary!(
                                            __tmp_76 = Rc::new(RefCell::new(
                                                ({
                                                    (((*self_.upgrade().deref()).len() - 1) as u64)
                                                })
                                                .format_into(&mut std::fmt::NumBuffer::new())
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
                                });
                                __tmp2.pop();
                                (Ptr::<i8>::from_string_literal(b")"))
                                    .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                __tmp2.push(0);
                                __tmp2
                            })
                        ))
                    )
                    .decay()),
                )
            })
        };
    }
}
pub fn throwing_basic_string_substr_49(
    __return: Ptr<Vec<i8>>,
    self_: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    mut n: usize,
) {
    let self_ = self_.const_cast();
    ({
        check_position_58(
            LvalueRef::bind((self_).clone()),
            pos,
            Ptr::<i8>::from_string_literal(b"substr"),
        )
    });
    __return.write({
        let mut __tmp1 = (*self_.upgrade().deref())[(pos)
            ..::std::cmp::min(
                (pos).saturating_add((n)),
                (*self_.upgrade().deref()).len().saturating_sub(1),
            )]
            .to_vec();
        __tmp1.push(0);
        __tmp1
    });
    return;
}
pub fn throwing_basic_string_erase_48(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut n: usize,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    ({
        check_position_58(
            LvalueRef::bind((self_).clone()),
            pos,
            Ptr::<i8>::from_string_literal(b"erase"),
        )
    });
    return LvalueRef::bind({
        self_.with_mut(|__v: &mut Vec<i8>| __v.replace_chars((pos), (n), &[]));
        (self_).clone()
    });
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
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<u64>, Value<Vec<i8>>)>,
        (RvalueRef<u64>, LvalueRef<Vec<i8>>),
        OrphanRuleMarker,
    > for (Value<u64>, Value<Vec<i8>>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<u64>, Value<Vec<i8>>)>>,
        p: Ptr<(Value<u64>, Value<Vec<i8>>)>,
        __args: (RvalueRef<u64>, LvalueRef<Vec<i8>>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<u64>, Value<Vec<i8>>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new((args_2.read()))),
                Rc::new(RefCell::new(({ (*args_3.upgrade().deref()).clone() }))),
            ));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<Op>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<Op>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<i32>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { type IndirectionResult = LvalueRef<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<std_type_index>, Value<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_type_index {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::constructor_3(__return.clone(), LvalueRef::bind((args ).clone() )) ;
} }
impl Constructor<(RvalueRef<Const<Self>>,)> for std_type_index {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::constructor_4(__return.clone(), RvalueRef::bind((args ).clone() )) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_type_index {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Insn {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for Insn {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_bitset_8__reference {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_bitset_8__reference::copy_assign is never defined")
    }
}
impl CopyAssignable for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::copy_assign is never defined") } }
impl MoveAssignable for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = kWords_27.with(|_| ());
    let _ = table__44.with(|_| ());
}
