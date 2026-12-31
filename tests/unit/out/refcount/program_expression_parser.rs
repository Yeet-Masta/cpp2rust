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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<f64>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<f64>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<f64>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<f64>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<f64>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<f64>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_basic_string_char__ {}
impl std_less_std_basic_string_char__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return (*a.upgrade().deref())
            .compare_chars((*b.upgrade().deref()).chars())
            .is_lt();
    }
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
    pub fn operator_ne(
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
        }) != 0);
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
pub struct std_function_double__const_std_vector_double__std_allocator_double___ref__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<
        std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_,
    >,
}
impl std_function_double__const_std_vector_double__std_allocator_double___ref__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std_function_double__const_std_vector_double__std_allocator_double___ref__>,
        >,
    ) {
        let other = other.const_cast();
        field!(this, callable_).write(Ptr::<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>::null() );
        if !((other.with(|__s| __s.callable_.clone())).is_null()) {
            let __rhs = ({
                std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::clone_virtual ( LvalueRef::bind(other.with(|__s| __s . callable_ .clone()) ) , )
            });
            field!(this, callable_).write(__rhs);
        }
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, callable_).write(other.with(|__s| __s.callable_.clone()));
        field!(other, callable_) .write( Ptr::<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>::null() ) ;
    }
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        args: LvalueRef<Const<CxxVector<f64>>>,
    ) -> f64 {
        let this = this.const_cast();
        let args = args.const_cast();
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            ({ throwing___throw_bad_function_call_0() });
        }
        return ({
            std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::call_virtual ( LvalueRef::bind(this .with(|__s| __s . callable_ .clone()) ) , LvalueRef ::bind ( (args ).clone() ) , )
        });
    }
    pub fn operator_assign_10_class__lambda_at_program_expression_parser_cpp_214_18__0(
        this: LvalueRef<Self>,
        f: RvalueRef<FnPtr<Generic>>,
    ) -> LvalueRef<std_function_double__const_std_vector_double__std_allocator_double___ref__> {
        let this = this.as_pointer();
        let f = f.as_pointer();
        let mut callable : Ptr< std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ > = ( { std_function_double__const_std_vector_double__std_allocator_double___ref__::make_17_class__lambda_at_program_expression_parser_cpp_214_18_ ( RvalueRef ::bind ( (f ).clone() ) , ) } ) ;
        {
            let __p = this.with(|__s| __s.callable_.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
        field!(this, callable_).write((callable).clone());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_10_class__lambda_at_program_expression_parser_cpp_220_19__0(
        this: LvalueRef<Self>,
        f: RvalueRef<FnPtr<Generic>>,
    ) -> LvalueRef<std_function_double__const_std_vector_double__std_allocator_double___ref__> {
        let this = this.as_pointer();
        let f = f.as_pointer();
        let mut callable : Ptr< std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ > = ( { std_function_double__const_std_vector_double__std_allocator_double___ref__::make_17_class__lambda_at_program_expression_parser_cpp_220_19_ ( RvalueRef ::bind ( (f ).clone() ) , ) } ) ;
        {
            let __p = this.with(|__s| __s.callable_.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
        field!(this, callable_).write((callable).clone());
        return LvalueRef::bind((this).clone());
    }
    fn make_17_class__lambda_at_program_expression_parser_cpp_214_18_(
        f: RvalueRef<FnPtr<Generic>>,
    ) -> Ptr<
        std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_,
    > {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    fn make_17_class__lambda_at_program_expression_parser_cpp_220_19_(
        f: RvalueRef<FnPtr<Generic>>,
    ) -> Ptr<
        std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_,
    > {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_double__const_std_vector_double__std_allocator_double___ref__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.callable_.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
impl Default for std_function_double__const_std_vector_double__std_allocator_double___ref__ {
    fn default() -> Self {
        {
            std_function_double__const_std_vector_double__std_allocator_double___ref__ { callable_ : Ptr::<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>::null() , }
        }
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ { #[offset(0)] #[byte_size(8)] pub __vptr: VPtr<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref__VTable>, }
pub struct std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref__VTable { pub __type: TypeInfo, pub __cast:  fn(Ptr< std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ > , ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>, pub __delete:  fn(Ptr< std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ > ), pub __destroy:  fn(Ptr< std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ > ), pub call:  fn(LvalueRef<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>, LvalueRef<Const<CxxVector<f64> >>)  -> f64 , pub clone:  fn(LvalueRef<Const<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>>, )  -> Ptr< std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ > , pub type_:  fn(LvalueRef<Const<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>>, )  -> LvalueRef<Const<std_type_info >>, }
impl std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ {
    const __VTABLE_0: std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref__VTable = std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>(c"St24__cpp2rust_callable_baseIdJRKSt6vectorIdSaIdEEEE"),__cast: |__this, __type|  { let __p = __this; if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>() { return Some(Box::new(__p.clone())); } None },__delete: |_| pure_virtual_call(),__destroy: |_| pure_virtual_call(),call: |__this, __a0,| pure_virtual_call(),clone: |__this, | pure_virtual_call(),type_: |__this, | pure_virtual_call(),};
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>,
        __a0: LvalueRef<Const<CxxVector<f64>>>,
    ) -> f64 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>>,
    ) -> Ptr<
        std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_,
    > {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic
    for std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr< std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ >,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ {
    fn delete_virtual(
        __p: Ptr< std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ >,
    ) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>,
    ) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ >>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0));
    }
}
impl Destructible
    for std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0));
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
pub struct std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base:
        std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_,
    #[offset(8)]
    #[byte_size(1)]
    f_: FnPtr<Generic>,
}
impl std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ { const __VTABLE_0: std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref__VTable = std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>(c"St19__cpp2rust_callableIZN4lang4EvalC1ERSt3mapINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEdSt4lessIS8_ESaISt4pairIKS8_dEEEEUlRT_E_dJRKSt6vectorIdSaIdEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,|  { std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_, __base))), __a0,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_, __base))), ) },}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>, __a0: LvalueRef<Const<CxxVector<f64> >>,)  -> f64 { std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>>, )  -> Ptr< std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ > { std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::clone_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::type__virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_> for std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ {  fn upcast(__p: Ptr< std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ > ) -> Ptr< std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_> for std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ {  fn downcast(__p: Ptr< std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ > ) -> Ptr< std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_, __base))) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ { pub  fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<Generic> >>, ) { let f = f.const_cast(); std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .copy_from() ); } pub  fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<Generic> >, ) { let f = f.as_pointer(); std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); } pub fn call ( this: LvalueRef<Self> , args: LvalueRef<Const<CxxVector<f64> >>, ) -> f64 { let this = this.as_pointer(); let args = args.const_cast(); { return ( { ({ ((*this .upgrade().deref()) . f_ ).clone() }) .spec::<fn(LvalueRef<Const<CxxVector<f64> >>,) -> f64 >(0) .call ( LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub fn clone ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ > { let this = this.const_cast(); return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} pub fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return LvalueRef ::bind ( (( { type_info_of_1 ( Ptr::<i8 >::from_string_literal(b"ZN4lang4EvalC1ERSt3mapINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEdSt4lessIS7_ESaISt4pairIKS7_dEEEEUlRT_E_" ) , ) } ) ).const_cast() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .copy_from() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base:
        std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_,
    #[offset(8)]
    #[byte_size(1)]
    f_: FnPtr<Generic>,
}
impl std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ { const __VTABLE_0: std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref__VTable = std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>(c"St19__cpp2rust_callableIZN4lang4EvalC1ERSt3mapINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEdSt4lessIS8_ESaISt4pairIKS8_dEEEEUlRT_E0_dJRKSt6vectorIdSaIdEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,|  { std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_, __base))), __a0,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_, __base))), ) },}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>, __a0: LvalueRef<Const<CxxVector<f64> >>,)  -> f64 { std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>>, )  -> Ptr< std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ > { std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::clone_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::type__virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_> for std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ {  fn upcast(__p: Ptr< std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ > ) -> Ptr< std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_> for std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ {  fn downcast(__p: Ptr< std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ > ) -> Ptr< std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_, __base))) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ { pub  fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<Generic> >>, ) { let f = f.const_cast(); std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .copy_from() ); } pub  fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<Generic> >, ) { let f = f.as_pointer(); std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); } pub fn call ( this: LvalueRef<Self> , args: LvalueRef<Const<CxxVector<f64> >>, ) -> f64 { let this = this.as_pointer(); let args = args.const_cast(); { return ( { ({ ((*this .upgrade().deref()) . f_ ).clone() }) .spec::<fn(LvalueRef<Const<CxxVector<f64> >>,) -> f64 >(0) .call ( LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub fn clone ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ > { let this = this.const_cast(); return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} pub fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return LvalueRef ::bind ( (( { type_info_of_1 ( Ptr::<i8 >::from_string_literal(b"ZN4lang4EvalC1ERSt3mapINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEdSt4lessIS7_ESaISt4pairIKS7_dEEEEUlRT_E0_" ) , ) } ) ).const_cast() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .copy_from() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); } }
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
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, LvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
    args: LvalueRef<Const<(Value<Vec<i8>>, Value<f64>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    args: RvalueRef<(Value<Vec<i8>>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
    args: RvalueRef<(Value<Vec<i8>>, Value<f64>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_8 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>)> >>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_9 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>)> >>, args: RvalueRef<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_10(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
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
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>,
            )>,
        >,
    >,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ >,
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
pub fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__>,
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
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_15(
    __return: Ptr<
        CxxAllocator<(
            Value<Vec<i8>>,
            Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>,
        )>,
    >,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>,
            )>,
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
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_18(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>,
            )>,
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
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_21(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>,
            )>,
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
pub fn __cpp2rust_move_allocator_22(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_23(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_24(
    allocator: LvalueRef<
        CxxAllocator<(
            Value<Vec<i8>>,
            Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>,
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            Value<Vec<i8>>,
            Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>,
        )>,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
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
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_27(
    allocator: LvalueRef<
        CxxAllocator<(
            Value<Vec<i8>>,
            Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>,
        )>,
    >,
    other: LvalueRef<
        Const<
            CxxAllocator<(
                Value<Vec<i8>>,
                Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>,
            )>,
        >,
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
pub struct std___cpp2rust_key_of_map_std_basic_string_char___int_ {}
impl std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    pub fn key(value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref___
{}
impl std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref___ { pub fn key ( value: LvalueRef<Const<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) >>, ) -> LvalueRef<Const<Vec<i8> >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___double_ {}
impl std___cpp2rust_key_of_map_std_basic_string_char___double_ {
    pub fn key(value: LvalueRef<Const<(Value<Vec<i8>>, Value<f64>)>>) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > = this .with(|__s| __s . __node_ .clone()) ;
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
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_10 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_11 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<f64>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_12 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<f64>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ >::default() , } } } }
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
pub struct std_domain_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_domain_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_domain_error>(c"St12domain_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_domain_error>(offset_of_field!(std_domain_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_domain_error>() {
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
                .derived_ptr::<std_domain_error>(offset_of_field!(std_domain_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_domain_error>(offset_of_field!(std_domain_error, __base));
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
impl Upcast<std_logic_error> for std_domain_error {
    fn upcast(__p: Ptr<std_domain_error>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_domain_error> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_domain_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_domain_error>(offset_of_field!(std_domain_error, __base))
        })
    }
}
impl Upcast<std_exception> for std_domain_error {
    fn upcast(__p: Ptr<std_domain_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_domain_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_domain_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_domain_error>(offset_of_field!(std_domain_error, __base))
        })
    }
}
impl Polymorphic for std_domain_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_domain_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_domain_error {
    fn delete_virtual(__p: Ptr<std_domain_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_domain_error {
    fn destroy_virtual(this: LvalueRef<std_domain_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_domain_error {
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
            .write(VPtr::new(&std_domain_error::__VTABLE_0));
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
            .write(VPtr::new(&std_domain_error::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_domain_error>>) {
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
            .write(VPtr::new(&std_domain_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_domain_error>) {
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
            .write(VPtr::new(&std_domain_error::__VTABLE_0));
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<i32>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base)))
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<i8> >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(<std_function_double__const_std_vector_double__std_allocator_double___ref__ >::default() ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (
        Value<Vec<i8>>,
        Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>,
    ),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ {  fn upcast(__p: Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ > ) -> Ptr< std___cpp2rust_tree_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____> for std___cpp2rust_tree_link {  fn downcast(__p: Ptr< std___cpp2rust_tree_link > ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____, __base))) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<f64>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<f64>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<Vec<i8>>>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()))
                .write((*key.upgrade().deref()).clone());
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_f64);
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<f64>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__, __base)))
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
pub fn __cpp2rust_tree_next_28(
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
pub fn __cpp2rust_tree_previous_29(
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
pub fn __cpp2rust_tree_replace_30(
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
pub fn __cpp2rust_tree_rotate_left_31(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_30((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_32(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_30((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_33(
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
                ({ __cpp2rust_tree_rotate_left_31((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_32((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_32((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_31((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_28(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = (( * this .upgrade().deref() ) ).clone() ;
        let __rhs = ({ __cpp2rust_tree_next_28(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
        >,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.const_cast();
        return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) ;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ > { let this = this.as_pointer(); let __rhs = ( { __cpp2rust_tree_next_28 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
let __rhs = ( { __cpp2rust_tree_next_28 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<f64>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__, __base))) , value) ) ;
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<Vec<i8>>, Value<f64>)> {
        let this = this.const_cast();
        return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_,
    > {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_28(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ = (( * this .upgrade().deref() ) ).clone() ;
        let __rhs = ({ __cpp2rust_tree_next_28(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<f64>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<f64>)>;
    type Reference = LvalueRef<(Value<Vec<i8>>, Value<f64>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_
{
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<
                std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_,
            >,
        >,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<f64>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<f64>)>;
    type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<f64>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_34(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_35(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_36(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_37(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_38(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_39(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<i32>)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::insert_42_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_13 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn find_55 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ { let this = this.const_cast(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__find_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_38 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_29 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_33 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_2, ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_42_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<Vec<i8>>, Value<i32>) > , mut last : Ptr< (Value<Vec<i8>>, Value<i32>) > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { { temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , ) } ) } ;
first . prefix_inc () ;
} } fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __find_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(
        Value<Vec<i8>>,
        Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>,
    )>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_15 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__find_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_4 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_39 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_4.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_5: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__new_75_struct_std_pair_const_class_std_basic_string_char___class_std_function_double__const_class_std_vector_double__ref____ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_29 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_33 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_6: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_6, ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_6.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___class_std_function_double__const_class_std_vector_double__ref_____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___class_std_function_double__const_class_std_vector_double__ref_____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char___class_std_function_double__const_class_std_vector_double__ref____ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __find_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_27 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<f64>)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<f64>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::insert_42_const_struct_std_pair_const_class_std_basic_string_char___double__ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_14 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__find_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_7 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_37 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_7.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_8: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___double_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___double_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_29 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___double_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_33 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___double_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___double_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_9: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_9, ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_9.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___double__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_42_const_struct_std_pair_const_class_std_basic_string_char___double__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<Vec<i8>>, Value<f64>) > , mut last : Ptr< (Value<Vec<i8>>, Value<f64>) > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { { temporary!(__tmp_10: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_10 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___double__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , ) } ) } ;
first . prefix_inc () ;
} } fn __new_75_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return ( { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___double__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<f64>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char___double_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<f64>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __find_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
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
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_> for std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ {  fn upcast(__p: Ptr< std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ > ) -> Ptr< std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___>(offset_of_field!(std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___, __base))) } }
impl std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___double__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___double__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_> for std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ {  fn upcast(__p: Ptr< std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ > ) -> Ptr< std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___>(offset_of_field!(std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___, __base))) } }
impl std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ { pub fn operator_index_3 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<f64 > { let this = this.as_pointer(); let key = key.const_cast(); return LvalueRef ::bind ( { temporary!(__tmp_12: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_11: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(((*((*temporary!(__tmp_12, ( { std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___::try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_12.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<f64>)> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_8 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_>, Value<bool>) > , key: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let key = key.const_cast(); ( { std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___::__try_emplace_12_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_>, Value<bool>) > , key: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_13: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_13 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__new_75_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_13.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___std_function_double__const_std_vector_double__ref____value_compare
{
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___std_function_double__const_std_vector_double__ref____value_compare { }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_> for std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ {  fn upcast(__p: Ptr< std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ > ) -> Ptr< std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____>(offset_of_field!(std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____, __base))) } }
impl std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<std_function_double__const_std_vector_double__std_allocator_double___ref__ > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_15: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_14: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(((*((*temporary!(__tmp_15, ( { std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_15.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____::__try_emplace_12_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_16: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_16 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_16.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_lang_Expr_ {}
impl std_default_delete_lang_Expr_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<lang_Expr>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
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
pub struct std_default_delete_lang_Assign_ {}
impl std_default_delete_lang_Assign_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<lang_Assign>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((48usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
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
pub struct std_default_delete_lang_Bin_ {}
impl std_default_delete_lang_Bin_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<lang_Bin>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((32usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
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
pub struct std_default_delete_lang_Num_ {}
impl std_default_delete_lang_Num_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<lang_Num>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((16usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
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
pub struct std_default_delete_lang_Var_ {}
impl std_default_delete_lang_Var_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<lang_Var>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((40usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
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
pub struct std_default_delete_lang_Call_ {}
impl std_default_delete_lang_Call_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<lang_Call>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((64usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
impl std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<lang_Expr>,
        _a1: LvalueRef<std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
impl std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        mut p: Ptr<lang_Expr>,
        _a1: LvalueRef<std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
impl std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        mut p: Ptr<lang_Expr>,
        _a1: LvalueRef<std___unique_ptr_data_lang_Num_ptr__std_default_delete_lang_Num___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
impl std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_ {
    pub fn constructor_4_4(
        this: Ptr<Self>,
        mut p: Ptr<lang_Expr>,
        _a1: LvalueRef<std___unique_ptr_data_lang_Var_ptr__std_default_delete_lang_Var___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
impl std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_ {
    pub fn constructor_4_5(
        this: Ptr<Self>,
        mut p: Ptr<lang_Expr>,
        _a1: LvalueRef<std___unique_ptr_data_lang_Call_ptr__std_default_delete_lang_Call___true_>,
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
pub struct std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<lang_Expr>,
}
impl std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_ {
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<lang_Expr>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_lang_Expr_> =
            Rc::new(RefCell::new(<std_default_delete_lang_Expr_>::default()));
        std_default_delete_lang_Expr_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<lang_Expr>) {
        let this = this.as_pointer();
        let mut old: Ptr<lang_Expr> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
    pub fn __assign_8_struct_lang_Assign_ptr_struct_std_default_delete_struct_lang_Assign__1(
        this: LvalueRef<Self>,
        mut p: Ptr<lang_Expr>,
        _a1: LvalueRef<
            std___unique_ptr_data_lang_Assign_ptr__std_default_delete_lang_Assign___true_,
        >,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
    pub fn __assign_8_struct_lang_Bin_ptr_struct_std_default_delete_struct_lang_Bin__1(
        this: LvalueRef<Self>,
        mut p: Ptr<lang_Expr>,
        _a1: LvalueRef<std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
    pub fn __assign_8_struct_lang_Expr_ptr_struct_std_default_delete_struct_lang_Expr__1(
        this: LvalueRef<Self>,
        mut p: Ptr<lang_Expr>,
        _a1: LvalueRef<std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_lang_Assign_ptr__std_default_delete_lang_Assign___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<lang_Assign>,
}
impl std___unique_ptr_data_lang_Assign_ptr__std_default_delete_lang_Assign___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<lang_Assign>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<lang_Assign>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_lang_Assign_> =
            Rc::new(RefCell::new(<std_default_delete_lang_Assign_>::default()));
        std_default_delete_lang_Assign_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<lang_Bin>,
}
impl std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<lang_Bin>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<lang_Bin>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_lang_Bin_> =
            Rc::new(RefCell::new(<std_default_delete_lang_Bin_>::default()));
        std_default_delete_lang_Bin_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_lang_Num_ptr__std_default_delete_lang_Num___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<lang_Num>,
}
impl std___unique_ptr_data_lang_Num_ptr__std_default_delete_lang_Num___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<lang_Num>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<lang_Num>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_lang_Num_> =
            Rc::new(RefCell::new(<std_default_delete_lang_Num_>::default()));
        std_default_delete_lang_Num_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_lang_Var_ptr__std_default_delete_lang_Var___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<lang_Var>,
}
impl std___unique_ptr_data_lang_Var_ptr__std_default_delete_lang_Var___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<lang_Var>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<lang_Var>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_lang_Var_> =
            Rc::new(RefCell::new(<std_default_delete_lang_Var_>::default()));
        std_default_delete_lang_Var_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_lang_Call_ptr__std_default_delete_lang_Call___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<lang_Call>,
}
impl std___unique_ptr_data_lang_Call_ptr__std_default_delete_lang_Call___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<lang_Call>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<lang_Call>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_lang_Call_> =
            Rc::new(RefCell::new(<std_default_delete_lang_Call_>::default()));
        std_default_delete_lang_Call_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    pub fn constructor_7_1(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::constructor_4_2(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            })
            .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
}
impl std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    pub fn constructor_7_2(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_lang_Num__std_default_delete_lang_Num__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::constructor_4_3(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_lang_Num__std_default_delete_lang_Num__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            })
            .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
}
impl std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    pub fn constructor_7_3(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_lang_Var__std_default_delete_lang_Var__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::constructor_4_4(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_lang_Var__std_default_delete_lang_Var__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            })
            .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
}
impl std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    pub fn constructor_7_4(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_lang_Call__std_default_delete_lang_Call__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::constructor_4_5(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_lang_Call__std_default_delete_lang_Call__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            })
            .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_,
}
impl std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<lang_Expr> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<lang_Expr> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<lang_Expr> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<lang_Expr> {
        let this = this.as_pointer();
        let mut p: Ptr<lang_Expr> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<lang_Expr>::null());
        return p;
    }
    pub fn operator_assign_11_struct_lang_Assign_struct_std_default_delete_struct_lang_Assign_(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__>,
    ) -> LvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::__assign_8_struct_lang_Assign_ptr_struct_std_default_delete_struct_lang_Assign__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , (( { std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__::release ( LvalueRef::bind((other ).clone()) , ) } ) ).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_11_struct_lang_Bin_struct_std_default_delete_struct_lang_Bin_(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__>,
    ) -> LvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::__assign_8_struct_lang_Bin_ptr_struct_std_default_delete_struct_lang_Bin__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , (( { std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__::release ( LvalueRef::bind((other ).clone()) , ) } ) ).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<lang_Expr>::null());
    }
}
impl MoveAssignable for std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
    ) -> LvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::__assign_8_struct_lang_Expr_ptr_struct_std_default_delete_struct_lang_Expr__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , ( { std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<lang_Assign>) {
        std___unique_ptr_data_lang_Assign_ptr__std_default_delete_lang_Assign___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_lang_Assign_ptr__std_default_delete_lang_Assign___true_,
}
impl std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<lang_Assign> {
        let this = this.as_pointer();
        let mut p: Ptr<lang_Assign> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<lang_Assign>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_lang_Assign_ptr__std_default_delete_lang_Assign___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<lang_Assign>::null());
    }
}
impl std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<lang_Bin>) {
        std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_,
}
impl std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<lang_Bin> {
        let this = this.as_pointer();
        let mut p: Ptr<lang_Bin> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<lang_Bin>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<lang_Bin>::null());
    }
}
impl std_unique_ptr_lang_Num__std_default_delete_lang_Num__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<lang_Num>) {
        std___unique_ptr_data_lang_Num_ptr__std_default_delete_lang_Num___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_lang_Num__std_default_delete_lang_Num__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_lang_Num_ptr__std_default_delete_lang_Num___true_,
}
impl std_unique_ptr_lang_Num__std_default_delete_lang_Num__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<lang_Num> {
        let this = this.as_pointer();
        let mut p: Ptr<lang_Num> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<lang_Num>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_lang_Num__std_default_delete_lang_Num__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_lang_Num_ptr__std_default_delete_lang_Num___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<lang_Num>::null());
    }
}
impl std_unique_ptr_lang_Var__std_default_delete_lang_Var__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<lang_Var>) {
        std___unique_ptr_data_lang_Var_ptr__std_default_delete_lang_Var___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_lang_Var__std_default_delete_lang_Var__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_lang_Var_ptr__std_default_delete_lang_Var___true_,
}
impl std_unique_ptr_lang_Var__std_default_delete_lang_Var__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<lang_Var> {
        let this = this.as_pointer();
        let mut p: Ptr<lang_Var> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<lang_Var>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_lang_Var__std_default_delete_lang_Var__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_lang_Var_ptr__std_default_delete_lang_Var___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<lang_Var>::null());
    }
}
impl std_unique_ptr_lang_Call__std_default_delete_lang_Call__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<lang_Call>) {
        std___unique_ptr_data_lang_Call_ptr__std_default_delete_lang_Call___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_lang_Call__std_default_delete_lang_Call__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_lang_Call_ptr__std_default_delete_lang_Call___true_,
}
impl std_unique_ptr_lang_Call__std_default_delete_lang_Call__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<lang_Call> {
        let this = this.as_pointer();
        let mut p: Ptr<lang_Call> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<lang_Call>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_lang_Call__std_default_delete_lang_Call__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_lang_Call_ptr__std_default_delete_lang_Call___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<lang_Call>::null());
    }
}
pub fn make_unique_40(
    __return: Ptr<std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__>,
    args_0: LvalueRef<Vec<i8>>,
    args_1: RvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__::constructor_3_1(
        __return.clone(),
        {
            let __p = Ptr::alloc(<lang_Assign as ZeroInitialization>::zero_init());
            {
                temporary!(__tmp_17: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_18: Value<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                lang_Assign::constructor_1(
                    __p.clone(),
                    ParameterObject::bind(temporary!(
                        __tmp_17 = Rc::new(RefCell::new((*args_0.upgrade().deref()).clone()))
                    )),
                    ParameterObject::bind(temporary!(
                        __tmp_18,
                        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
                            __tmp_18.as_pointer(),
                            RvalueRef::bind((args_1).clone())
                        )
                    )),
                )
            };
            __p
        },
    );
    return;
}
pub fn make_unique_41(
    __return: Ptr<std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__>,
    args_0: LvalueRef<i8>,
    args_1: RvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
    args_2: RvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<lang_Bin as ZeroInitialization>::zero_init());
        {
            temporary!(__tmp_19: Value<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_20: Value<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            lang_Bin::constructor_1(
                __p.clone(),
                (args_0.read()),
                ParameterObject::bind(temporary!(
                    __tmp_19,
                    std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
                        __tmp_19.as_pointer(),
                        RvalueRef::bind((args_1).clone())
                    )
                )),
                ParameterObject::bind(temporary!(
                    __tmp_20,
                    std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
                        __tmp_20.as_pointer(),
                        RvalueRef::bind((args_2).clone())
                    )
                )),
            )
        };
        __p
    });
    return;
}
pub fn make_unique_42(
    __return: Ptr<std_unique_ptr_lang_Num__std_default_delete_lang_Num__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_lang_Num__std_default_delete_lang_Num__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<lang_Num as ZeroInitialization>::zero_init());
        lang_Num::constructor_1(__p.clone(), ((args.read()) as f64));
        __p
    });
    return;
}
pub fn make_unique_43(
    __return: Ptr<std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__>,
    args_0: RvalueRef<i8>,
    args_1: RvalueRef<std_unique_ptr_lang_Num__std_default_delete_lang_Num__>,
    args_2: RvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<lang_Bin as ZeroInitialization>::zero_init());
        {
            temporary!(__tmp_21: Value<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_22: Value<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            lang_Bin::constructor_1(
                __p.clone(),
                (args_0.read()),
                ParameterObject::bind(temporary!(
                    __tmp_21,
                    std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_7_2(
                        __tmp_21.as_pointer(),
                        RvalueRef::bind((args_1).clone())
                    )
                )),
                ParameterObject::bind(temporary!(
                    __tmp_22,
                    std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
                        __tmp_22.as_pointer(),
                        RvalueRef::bind((args_2).clone())
                    )
                )),
            )
        };
        __p
    });
    return;
}
pub fn make_unique_44(
    __return: Ptr<std_unique_ptr_lang_Num__std_default_delete_lang_Num__>,
    args: LvalueRef<f64>,
) {
    let args = args.as_pointer();
    std_unique_ptr_lang_Num__std_default_delete_lang_Num__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<lang_Num as ZeroInitialization>::zero_init());
        lang_Num::constructor_1(__p.clone(), (args.read()));
        __p
    });
    return;
}
pub fn make_unique_45(
    __return: Ptr<std_unique_ptr_lang_Var__std_default_delete_lang_Var__>,
    args: LvalueRef<Vec<i8>>,
) {
    let args = args.as_pointer();
    std_unique_ptr_lang_Var__std_default_delete_lang_Var__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<lang_Var as ZeroInitialization>::zero_init());
        {
            temporary!(__tmp_23: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            lang_Var::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_23 = Rc::new(RefCell::new((*args.upgrade().deref()).clone()))
                )),
            )
        };
        __p
    });
    return;
}
pub fn make_unique_46(
    __return: Ptr<std_unique_ptr_lang_Call__std_default_delete_lang_Call__>,
    args_0: LvalueRef<Vec<i8>>,
    args_1: RvalueRef<CxxVector<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    std_unique_ptr_lang_Call__std_default_delete_lang_Call__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<lang_Call as ZeroInitialization>::zero_init());
        {
            temporary!(__tmp_24: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_25: Value<CxxVector<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            lang_Call::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_24 = Rc::new(RefCell::new((*args_0.upgrade().deref()).clone()))
                )),
                ParameterObject::bind(temporary!(
                    __tmp_25,
                    CxxVector::construct(
                        (__tmp_25.as_pointer()),
                        (((args_1).clone()).bind_rvalue(),)
                    )
                )),
            )
        };
        __p
    });
    return;
}
pub type lang_Tok = i32;
pub const lang_Tok_Num: lang_Tok = 0;
pub const lang_Tok_Id: lang_Tok = 1;
pub const lang_Tok_Op: lang_Tok = 2;
pub const lang_Tok_LParen: lang_Tok = 3;
pub const lang_Tok_RParen: lang_Tok = 4;
pub const lang_Tok_Comma: lang_Tok = 5;
pub const lang_Tok_End: lang_Tok = 6;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct lang_Token {
    #[offset(0)]
    #[byte_size(4)]
    pub kind: lang_Tok,
    #[offset(8)]
    #[byte_size(32)]
    pub text: Vec<i8>,
    #[offset(40)]
    pub value: f64,
}
impl lang_Token {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<lang_Token>) {
        let _a0 = _a0.as_pointer();
        field!(this, kind).write({ (*_a0.upgrade().deref()).kind });
        field!(this, text).write(field!(_a0, text).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, text)));
            }
        });
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, kind).write(<lang_Tok>::default());
        field!(this, text).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, text)));
            }
        });
        field!(this, value).write(0_f64);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct lang_SyntaxError {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
    #[offset(40)]
    at_: usize,
}
impl lang_SyntaxError {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<lang_SyntaxError>(c"N4lang11SyntaxErrorE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<lang_SyntaxError>(offset_of_field!(lang_SyntaxError, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_SyntaxError>() {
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
                .derived_ptr::<lang_SyntaxError>(offset_of_field!(lang_SyntaxError, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<lang_SyntaxError>(offset_of_field!(lang_SyntaxError, __base));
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
impl Upcast<std_runtime_error> for lang_SyntaxError {
    fn upcast(__p: Ptr<lang_SyntaxError>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<lang_SyntaxError> for std_runtime_error {
    fn downcast(__p: Ptr<std_runtime_error>) -> Ptr<lang_SyntaxError> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<lang_SyntaxError>(offset_of_field!(lang_SyntaxError, __base))
        })
    }
}
impl Upcast<std_exception> for lang_SyntaxError {
    fn upcast(__p: Ptr<lang_SyntaxError>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<lang_SyntaxError> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<lang_SyntaxError> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<lang_SyntaxError>(offset_of_field!(lang_SyntaxError, __base))
        })
    }
}
impl Polymorphic for lang_SyntaxError {
    fn dynamic_cast<__D: 'static>(__p: Ptr<lang_SyntaxError>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl lang_SyntaxError {
    fn delete_virtual(__p: Ptr<lang_SyntaxError>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl lang_SyntaxError {
    fn destroy_virtual(this: LvalueRef<lang_SyntaxError>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl lang_SyntaxError {
    pub fn constructor_1(this: Ptr<Self>, m: LvalueRef<Const<Vec<i8>>>, mut at: usize) {
        let m = m.const_cast();
        {
            temporary!(__tmp_27: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_26: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_26 = Rc::new(RefCell::new({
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
                                __tmp_27 = Rc::new(RefCell::new(
                                    (at as u64)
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
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&lang_SyntaxError::__VTABLE_0));
        field!(this, at_).write(at);
    }
    pub fn at(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.at_);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<lang_SyntaxError>>) {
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
            .write(VPtr::new(&lang_SyntaxError::__VTABLE_0));
        field!(this, at_).write(_a0.with(|__s| __s.at_));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<lang_SyntaxError>) {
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
            .write(VPtr::new(&lang_SyntaxError::__VTABLE_0));
        field!(this, at_).write({ (*_a0.upgrade().deref()).at_ });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct lang_Lexer {
    #[offset(0)]
    #[byte_size(32)]
    src_: Vec<i8>,
    #[offset(32)]
    pos_: usize,
}
impl lang_Lexer {
    pub fn constructor_1(this: Ptr<Self>, s: ParameterObject<Vec<i8>>) {
        let s = s.as_pointer();
        field!(this, src_).write(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, src_)));
            }
        });
        field!(this, pos_).write(0_usize);
    }
    pub fn next(this: LvalueRef<Self>, __return: Ptr<lang_Token>) {
        let this = this.as_pointer();
        'loop_: while (this.with(|__s| __s.pos_) < (((*this.upgrade().deref()).src_).len() - 1))
            && (libcc2rs::ctype::isspace(
                (((vec_elem!(this, src_, this.with(|__s| __s.pos_)).read()) as u8) as i32),
            ) != 0)
        {
            field!(this, pos_).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
        if (this.with(|__s| __s.pos_) == (((*this.upgrade().deref()).src_).len() - 1)) {
            __return.write(lang_Token {
                kind: lang_Tok_End,
                text: {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                },
                value: 0_f64,
            });
            return;
        }
        let mut c: i8 = (vec_elem!(this, src_, this.with(|__s| __s.pos_)).read());
        if (libcc2rs::ctype::isdigit(((c as u8) as i32)) != 0)
            || ((c as i32) == (('.' as i8) as i32))
        {
            let used: Value<usize> = Rc::new(RefCell::new(0_usize));
            let mut v: f64 = {
                temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_28,
                        ({
                            throwing_basic_string_substr_47(
                                __tmp_28.as_pointer(),
                                LvalueRef::bind(field_ref!(this, src_).as_pointer()),
                                this.with(|__s| __s.pos_),
                                usize::MAX,
                            )
                        })
                    );
                    stod_48(LvalueRef::bind(__tmp_28.as_pointer()), (used.as_pointer()))
                })
            };
            object!(t, (Vec<i8>), |t| ({
                throwing_basic_string_substr_47(
                    t.clone(),
                    LvalueRef::bind(field_ref!(this, src_).as_pointer()),
                    this.with(|__s| __s.pos_),
                    { (*used.borrow()) },
                )
            }));
            field!(this, pos_)
                .write({ (this.with(|__s| __s.pos_)).wrapping_add((*used.borrow())) });
            __return.write(lang_Token {
                kind: lang_Tok_Num,
                text: (*t.borrow()).clone(),
                value: v,
            });
            return;
        }
        if (libcc2rs::ctype::isalpha(((c as u8) as i32)) != 0) {
            let mut b: usize = this.with(|__s| __s.pos_);
            'loop_: while (this.with(|__s| __s.pos_) < (((*this.upgrade().deref()).src_).len() - 1))
                && (libcc2rs::ctype::isalnum(
                    (((vec_elem!(this, src_, this.with(|__s| __s.pos_)).read()) as u8) as i32),
                ) != 0)
            {
                field!(this, pos_).with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
            {
                (field_ptr!(__return.clone(), kind)).write(lang_Tok_Id);
                ({
                    throwing_basic_string_substr_47(
                        field_ptr!(__return.clone(), text),
                        LvalueRef::bind(field_ref!(this, src_).as_pointer()),
                        b,
                        (this.with(|__s| __s.pos_)).wrapping_sub(b),
                    )
                });
                let _unwind = ::libcc2rs::UnwindGuard::new({
                    let __field = field_ptr!(__return.clone(), text);
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                    }
                });
                (field_ptr!(__return.clone(), value)).write(0_f64);
            };
            return;
        }
        field!(this, pos_).with_mut(|__v| {
            __v.prefix_inc();
        });
        switch!(match (c as i32) {
            __v if __v == (('(' as i8) as i32) => {
                __return.write(lang_Token {
                    kind: lang_Tok_LParen,
                    text: {
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"(")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    },
                    value: 0_f64,
                });
                return;
            }
            __v if __v == ((')' as i8) as i32) => {
                __return.write(lang_Token {
                    kind: lang_Tok_RParen,
                    text: {
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b")")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    },
                    value: 0_f64,
                });
                return;
            }
            __v if __v == ((',' as i8) as i32) => {
                __return.write(lang_Token {
                    kind: lang_Tok_Comma,
                    text: {
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b",")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    },
                    value: 0_f64,
                });
                return;
            }
            __v if __v == (('+' as i8) as i32)
                || __v == (('-' as i8) as i32)
                || __v == (('*' as i8) as i32)
                || __v == (('/' as i8) as i32)
                || __v == (('^' as i8) as i32)
                || __v == (('=' as i8) as i32) =>
            {
                __return.write(lang_Token {
                    kind: lang_Tok_Op,
                    text: vec![(c); (1_usize) as usize]
                        .iter()
                        .cloned()
                        .chain(std::iter::once(0))
                        .collect::<Vec<_>>(),
                    value: 0_f64,
                });
                return;
            }
            _ => {
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(<lang_SyntaxError as ZeroInitialization>::zero_init());
                        {
                            temporary!(__tmp_29: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            lang_SyntaxError::constructor_1(
                                __p.clone(),
                                LvalueRef::bind(temporary!(
                                    __tmp_29 = Rc::new(RefCell::new({
                                        let mut __tmp2 = ({
                                            let mut __s = ({
                                                let mut __bytes = (Ptr::<i8>::from_string_literal(
                                                    b"bad character \'",
                                                ))
                                                .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            });
                                            __s.append_chars(&[(c)]);
                                            __s
                                        });
                                        __tmp2.pop();
                                        (Ptr::<i8>::from_string_literal(b"\'"))
                                            .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                        __tmp2.push(0);
                                        __tmp2
                                    }))
                                )),
                                (this.with(|__s| __s.pos_)).wrapping_sub(1_usize),
                            )
                        };
                        __p
                    },
                    "SyntaxError",
                    [
                        ("N4lang11SyntaxErrorE", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St9exception", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                    ],
                );
            }
        });
        panic!("ub: non-void function does not return a value")
    }
    pub fn pos(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.pos_);
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<lang_Lexer>) {
        let _a0 = _a0.as_pointer();
        field!(this, src_).write(field!(_a0, src_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, src_)));
            }
        });
        field!(this, pos_).write({ (*_a0.upgrade().deref()).pos_ });
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct lang_Visitor {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<lang_Visitor_VTable>,
}
pub struct lang_Visitor_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<lang_Visitor>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<lang_Visitor>),
    pub __destroy: fn(Ptr<lang_Visitor>),
    pub visit_2: fn(LvalueRef<lang_Visitor>, LvalueRef<Const<lang_Num>>),
    pub visit_3: fn(LvalueRef<lang_Visitor>, LvalueRef<Const<lang_Var>>),
    pub visit_4: fn(LvalueRef<lang_Visitor>, LvalueRef<Const<lang_Bin>>),
    pub visit_5: fn(LvalueRef<lang_Visitor>, LvalueRef<Const<lang_Call>>),
    pub visit_6: fn(LvalueRef<lang_Visitor>, LvalueRef<Const<lang_Assign>>),
}
impl lang_Visitor {
    const __VTABLE_0: lang_Visitor_VTable = lang_Visitor_VTable {
        __type: TypeInfo::of::<lang_Visitor>(c"N4lang7VisitorE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Visitor>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        visit_2: |__this, __a0| pure_virtual_call(),
        visit_3: |__this, __a0| pure_virtual_call(),
        visit_4: |__this, __a0| pure_virtual_call(),
        visit_5: |__this, __a0| pure_virtual_call(),
        visit_6: |__this, __a0| pure_virtual_call(),
    };
    pub fn visit_2_virtual(this: LvalueRef<lang_Visitor>, __a0: LvalueRef<Const<lang_Num>>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().visit_2;
        __f(this, __a0)
    }
    pub fn visit_3_virtual(this: LvalueRef<lang_Visitor>, __a0: LvalueRef<Const<lang_Var>>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().visit_3;
        __f(this, __a0)
    }
    pub fn visit_4_virtual(this: LvalueRef<lang_Visitor>, __a0: LvalueRef<Const<lang_Bin>>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().visit_4;
        __f(this, __a0)
    }
    pub fn visit_5_virtual(this: LvalueRef<lang_Visitor>, __a0: LvalueRef<Const<lang_Call>>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().visit_5;
        __f(this, __a0)
    }
    pub fn visit_6_virtual(this: LvalueRef<lang_Visitor>, __a0: LvalueRef<Const<lang_Assign>>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().visit_6;
        __f(this, __a0)
    }
}
impl Polymorphic for lang_Visitor {
    fn dynamic_cast<__D: 'static>(__p: Ptr<lang_Visitor>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl lang_Visitor {
    fn delete_virtual(__p: Ptr<lang_Visitor>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl lang_Visitor {
    fn destroy_virtual(this: LvalueRef<lang_Visitor>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl lang_Visitor {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<lang_Visitor>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&lang_Visitor::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&lang_Visitor::__VTABLE_0));
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct lang_Expr {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<lang_Expr_VTable>,
}
pub struct lang_Expr_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<lang_Expr>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<lang_Expr>),
    pub __destroy: fn(Ptr<lang_Expr>),
    pub accept: fn(LvalueRef<Const<lang_Expr>>, LvalueRef<lang_Visitor>),
}
impl lang_Expr {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Expr>(c"N4lang4ExprE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        accept: |__this, __a0| pure_virtual_call(),
    };
    pub fn accept_virtual(this: LvalueRef<Const<lang_Expr>>, __a0: LvalueRef<lang_Visitor>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().accept;
        __f(this, __a0)
    }
}
impl Polymorphic for lang_Expr {
    fn dynamic_cast<__D: 'static>(__p: Ptr<lang_Expr>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl lang_Expr {
    fn delete_virtual(__p: Ptr<lang_Expr>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl lang_Expr {
    fn destroy_virtual(this: LvalueRef<lang_Expr>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl lang_Expr {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<lang_Expr>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&lang_Expr::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&lang_Expr::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct lang_Node_lang_Num_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: lang_Expr,
}
impl lang_Node_lang_Num_ {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Node_lang_Num_>(c"N4lang4NodeINS_3NumEEE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Num_>(offset_of_field!(lang_Node_lang_Num_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Num_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Num_>(offset_of_field!(lang_Node_lang_Num_, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Num_>(offset_of_field!(lang_Node_lang_Num_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| {
            lang_Node_lang_Num_::accept(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<lang_Node_lang_Num_>(
                    offset_of_field!(lang_Node_lang_Num_, __base),
                )),
                __a0,
            )
        },
    };
    pub fn accept_virtual(
        this: LvalueRef<Const<lang_Node_lang_Num_>>,
        __a0: LvalueRef<lang_Visitor>,
    ) {
        lang_Expr::accept_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<lang_Expr> for lang_Node_lang_Num_ {
    fn upcast(__p: Ptr<lang_Node_lang_Num_>) -> Ptr<lang_Expr> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<lang_Node_lang_Num_> for lang_Expr {
    fn downcast(__p: Ptr<lang_Expr>) -> Ptr<lang_Node_lang_Num_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<lang_Node_lang_Num_>(offset_of_field!(lang_Node_lang_Num_, __base))
        })
    }
}
impl Polymorphic for lang_Node_lang_Num_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<lang_Node_lang_Num_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl lang_Node_lang_Num_ {
    fn delete_virtual(__p: Ptr<lang_Node_lang_Num_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl lang_Node_lang_Num_ {
    fn destroy_virtual(this: LvalueRef<lang_Node_lang_Num_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl lang_Node_lang_Num_ {
    pub fn accept(this: LvalueRef<Const<Self>>, v: LvalueRef<lang_Visitor>) {
        let this = this.const_cast();
        let v = v.as_pointer();
        ({
            lang_Visitor::visit_2_virtual(
                LvalueRef::bind((v).clone()),
                LvalueRef::bind(
                    ((this).clone()).derived_ptr::<lang_Num>(offset_of_field!(lang_Num, __base)),
                ),
            )
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<lang_Node_lang_Num_>>) {
        let _a0 = _a0.const_cast();
        lang_Expr::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Node_lang_Num_::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<lang_Node_lang_Num_>) {
        let _a0 = _a0.as_pointer();
        lang_Expr::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Node_lang_Num_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        lang_Expr::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Node_lang_Num_::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct lang_Node_lang_Var_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: lang_Expr,
}
impl lang_Node_lang_Var_ {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Node_lang_Var_>(c"N4lang4NodeINS_3VarEEE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Var_>(offset_of_field!(lang_Node_lang_Var_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Var_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Var_>(offset_of_field!(lang_Node_lang_Var_, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Var_>(offset_of_field!(lang_Node_lang_Var_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| {
            lang_Node_lang_Var_::accept(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<lang_Node_lang_Var_>(
                    offset_of_field!(lang_Node_lang_Var_, __base),
                )),
                __a0,
            )
        },
    };
    pub fn accept_virtual(
        this: LvalueRef<Const<lang_Node_lang_Var_>>,
        __a0: LvalueRef<lang_Visitor>,
    ) {
        lang_Expr::accept_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<lang_Expr> for lang_Node_lang_Var_ {
    fn upcast(__p: Ptr<lang_Node_lang_Var_>) -> Ptr<lang_Expr> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<lang_Node_lang_Var_> for lang_Expr {
    fn downcast(__p: Ptr<lang_Expr>) -> Ptr<lang_Node_lang_Var_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<lang_Node_lang_Var_>(offset_of_field!(lang_Node_lang_Var_, __base))
        })
    }
}
impl Polymorphic for lang_Node_lang_Var_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<lang_Node_lang_Var_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl lang_Node_lang_Var_ {
    fn delete_virtual(__p: Ptr<lang_Node_lang_Var_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl lang_Node_lang_Var_ {
    fn destroy_virtual(this: LvalueRef<lang_Node_lang_Var_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl lang_Node_lang_Var_ {
    pub fn accept(this: LvalueRef<Const<Self>>, v: LvalueRef<lang_Visitor>) {
        let this = this.const_cast();
        let v = v.as_pointer();
        ({
            lang_Visitor::visit_3_virtual(
                LvalueRef::bind((v).clone()),
                LvalueRef::bind(
                    ((this).clone()).derived_ptr::<lang_Var>(offset_of_field!(lang_Var, __base)),
                ),
            )
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<lang_Node_lang_Var_>>) {
        let _a0 = _a0.const_cast();
        lang_Expr::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Node_lang_Var_::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<lang_Node_lang_Var_>) {
        let _a0 = _a0.as_pointer();
        lang_Expr::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Node_lang_Var_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        lang_Expr::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Node_lang_Var_::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct lang_Node_lang_Bin_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: lang_Expr,
}
impl lang_Node_lang_Bin_ {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Node_lang_Bin_>(c"N4lang4NodeINS_3BinEEE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Bin_>(offset_of_field!(lang_Node_lang_Bin_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Bin_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Bin_>(offset_of_field!(lang_Node_lang_Bin_, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Bin_>(offset_of_field!(lang_Node_lang_Bin_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| {
            lang_Node_lang_Bin_::accept(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<lang_Node_lang_Bin_>(
                    offset_of_field!(lang_Node_lang_Bin_, __base),
                )),
                __a0,
            )
        },
    };
    pub fn accept_virtual(
        this: LvalueRef<Const<lang_Node_lang_Bin_>>,
        __a0: LvalueRef<lang_Visitor>,
    ) {
        lang_Expr::accept_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<lang_Expr> for lang_Node_lang_Bin_ {
    fn upcast(__p: Ptr<lang_Node_lang_Bin_>) -> Ptr<lang_Expr> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<lang_Node_lang_Bin_> for lang_Expr {
    fn downcast(__p: Ptr<lang_Expr>) -> Ptr<lang_Node_lang_Bin_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<lang_Node_lang_Bin_>(offset_of_field!(lang_Node_lang_Bin_, __base))
        })
    }
}
impl Polymorphic for lang_Node_lang_Bin_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<lang_Node_lang_Bin_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl lang_Node_lang_Bin_ {
    fn delete_virtual(__p: Ptr<lang_Node_lang_Bin_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl lang_Node_lang_Bin_ {
    fn destroy_virtual(this: LvalueRef<lang_Node_lang_Bin_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl lang_Node_lang_Bin_ {
    pub fn accept(this: LvalueRef<Const<Self>>, v: LvalueRef<lang_Visitor>) {
        let this = this.const_cast();
        let v = v.as_pointer();
        ({
            lang_Visitor::visit_4_virtual(
                LvalueRef::bind((v).clone()),
                LvalueRef::bind(
                    ((this).clone()).derived_ptr::<lang_Bin>(offset_of_field!(lang_Bin, __base)),
                ),
            )
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<lang_Node_lang_Bin_>>) {
        let _a0 = _a0.const_cast();
        lang_Expr::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Node_lang_Bin_::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<lang_Node_lang_Bin_>) {
        let _a0 = _a0.as_pointer();
        lang_Expr::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Node_lang_Bin_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        lang_Expr::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Node_lang_Bin_::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct lang_Node_lang_Call_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: lang_Expr,
}
impl lang_Node_lang_Call_ {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Node_lang_Call_>(c"N4lang4NodeINS_4CallEEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<lang_Node_lang_Call_>(offset_of_field!(
                lang_Node_lang_Call_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Call_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<lang_Node_lang_Call_>(offset_of_field!(
                lang_Node_lang_Call_,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<lang_Node_lang_Call_>(offset_of_field!(
                lang_Node_lang_Call_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| {
            lang_Node_lang_Call_::accept(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<lang_Node_lang_Call_>(
                    offset_of_field!(lang_Node_lang_Call_, __base),
                )),
                __a0,
            )
        },
    };
    pub fn accept_virtual(
        this: LvalueRef<Const<lang_Node_lang_Call_>>,
        __a0: LvalueRef<lang_Visitor>,
    ) {
        lang_Expr::accept_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<lang_Expr> for lang_Node_lang_Call_ {
    fn upcast(__p: Ptr<lang_Node_lang_Call_>) -> Ptr<lang_Expr> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<lang_Node_lang_Call_> for lang_Expr {
    fn downcast(__p: Ptr<lang_Expr>) -> Ptr<lang_Node_lang_Call_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<lang_Node_lang_Call_>(offset_of_field!(lang_Node_lang_Call_, __base))
        })
    }
}
impl Polymorphic for lang_Node_lang_Call_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<lang_Node_lang_Call_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl lang_Node_lang_Call_ {
    fn delete_virtual(__p: Ptr<lang_Node_lang_Call_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl lang_Node_lang_Call_ {
    fn destroy_virtual(this: LvalueRef<lang_Node_lang_Call_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl lang_Node_lang_Call_ {
    pub fn accept(this: LvalueRef<Const<Self>>, v: LvalueRef<lang_Visitor>) {
        let this = this.const_cast();
        let v = v.as_pointer();
        ({
            lang_Visitor::visit_5_virtual(
                LvalueRef::bind((v).clone()),
                LvalueRef::bind(
                    ((this).clone()).derived_ptr::<lang_Call>(offset_of_field!(lang_Call, __base)),
                ),
            )
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<lang_Node_lang_Call_>>) {
        let _a0 = _a0.const_cast();
        lang_Expr::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Node_lang_Call_::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<lang_Node_lang_Call_>) {
        let _a0 = _a0.as_pointer();
        lang_Expr::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Node_lang_Call_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        lang_Expr::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Node_lang_Call_::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct lang_Node_lang_Assign_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: lang_Expr,
}
impl lang_Node_lang_Assign_ {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Node_lang_Assign_>(c"N4lang4NodeINS_6AssignEEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<lang_Node_lang_Assign_>(offset_of_field!(
                lang_Node_lang_Assign_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Assign_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<lang_Node_lang_Assign_>(offset_of_field!(
                lang_Node_lang_Assign_,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<lang_Node_lang_Assign_>(offset_of_field!(
                lang_Node_lang_Assign_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| {
            lang_Node_lang_Assign_::accept(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<lang_Node_lang_Assign_>(
                    offset_of_field!(lang_Node_lang_Assign_, __base),
                )),
                __a0,
            )
        },
    };
    pub fn accept_virtual(
        this: LvalueRef<Const<lang_Node_lang_Assign_>>,
        __a0: LvalueRef<lang_Visitor>,
    ) {
        lang_Expr::accept_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<lang_Expr> for lang_Node_lang_Assign_ {
    fn upcast(__p: Ptr<lang_Node_lang_Assign_>) -> Ptr<lang_Expr> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<lang_Node_lang_Assign_> for lang_Expr {
    fn downcast(__p: Ptr<lang_Expr>) -> Ptr<lang_Node_lang_Assign_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<lang_Node_lang_Assign_>(offset_of_field!(
                lang_Node_lang_Assign_,
                __base
            ))
        })
    }
}
impl Polymorphic for lang_Node_lang_Assign_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<lang_Node_lang_Assign_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl lang_Node_lang_Assign_ {
    fn delete_virtual(__p: Ptr<lang_Node_lang_Assign_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl lang_Node_lang_Assign_ {
    fn destroy_virtual(this: LvalueRef<lang_Node_lang_Assign_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl lang_Node_lang_Assign_ {
    pub fn accept(this: LvalueRef<Const<Self>>, v: LvalueRef<lang_Visitor>) {
        let this = this.const_cast();
        let v = v.as_pointer();
        ({
            lang_Visitor::visit_6_virtual(
                LvalueRef::bind((v).clone()),
                LvalueRef::bind(
                    ((this).clone())
                        .derived_ptr::<lang_Assign>(offset_of_field!(lang_Assign, __base)),
                ),
            )
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<lang_Node_lang_Assign_>>) {
        let _a0 = _a0.const_cast();
        lang_Expr::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Node_lang_Assign_::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<lang_Node_lang_Assign_>) {
        let _a0 = _a0.as_pointer();
        lang_Expr::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Node_lang_Assign_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        lang_Expr::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Node_lang_Assign_::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct lang_Num {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: lang_Node_lang_Num_,
    #[offset(8)]
    pub v: f64,
}
impl lang_Num {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Num>(c"N4lang3NumE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Num_>(offset_of_field!(lang_Node_lang_Num_, __base))
                .derived_ptr::<lang_Num>(offset_of_field!(lang_Num, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Num>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Num_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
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
                .derived_ptr::<lang_Node_lang_Num_>(offset_of_field!(lang_Node_lang_Num_, __base))
                .derived_ptr::<lang_Num>(offset_of_field!(lang_Num, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Num_>(offset_of_field!(lang_Node_lang_Num_, __base))
                .derived_ptr::<lang_Num>(offset_of_field!(lang_Num, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| {
            lang_Node_lang_Num_::accept(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<lang_Node_lang_Num_>(
                    offset_of_field!(lang_Node_lang_Num_, __base),
                )),
                __a0,
            )
        },
    };
}
impl Upcast<lang_Node_lang_Num_> for lang_Num {
    fn upcast(__p: Ptr<lang_Num>) -> Ptr<lang_Node_lang_Num_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<lang_Num> for lang_Node_lang_Num_ {
    fn downcast(__p: Ptr<lang_Node_lang_Num_>) -> Ptr<lang_Num> {
        (__p).map_non_null(|__p| __p.derived_ptr::<lang_Num>(offset_of_field!(lang_Num, __base)))
    }
}
impl Upcast<lang_Expr> for lang_Num {
    fn upcast(__p: Ptr<lang_Num>) -> Ptr<lang_Expr> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<lang_Num> for lang_Expr {
    fn downcast(__p: Ptr<lang_Expr>) -> Ptr<lang_Num> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<lang_Node_lang_Num_>(offset_of_field!(lang_Node_lang_Num_, __base))
                .derived_ptr::<lang_Num>(offset_of_field!(lang_Num, __base))
        })
    }
}
impl Polymorphic for lang_Num {
    fn dynamic_cast<__D: 'static>(__p: Ptr<lang_Num>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl lang_Num {
    fn delete_virtual(__p: Ptr<lang_Num>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl lang_Num {
    fn destroy_virtual(this: LvalueRef<lang_Num>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl lang_Num {
    pub fn constructor_1(this: Ptr<Self>, mut v: f64) {
        lang_Node_lang_Num_::constructor_1(field_ptr!(this, __base));
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&lang_Num::__VTABLE_0));
        field!(this, v).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<lang_Num>>) {
        let _a0 = _a0.const_cast();
        lang_Node_lang_Num_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&lang_Num::__VTABLE_0));
        field!(this, v).write(_a0.with(|__s| __s.v));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<lang_Num>) {
        let _a0 = _a0.as_pointer();
        lang_Node_lang_Num_::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&lang_Num::__VTABLE_0));
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct lang_Var {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: lang_Node_lang_Var_,
    #[offset(8)]
    #[byte_size(32)]
    pub n: Vec<i8>,
}
impl lang_Var {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Var>(c"N4lang3VarE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Var_>(offset_of_field!(lang_Node_lang_Var_, __base))
                .derived_ptr::<lang_Var>(offset_of_field!(lang_Var, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Var>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Var_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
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
                .derived_ptr::<lang_Node_lang_Var_>(offset_of_field!(lang_Node_lang_Var_, __base))
                .derived_ptr::<lang_Var>(offset_of_field!(lang_Var, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Var_>(offset_of_field!(lang_Node_lang_Var_, __base))
                .derived_ptr::<lang_Var>(offset_of_field!(lang_Var, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| {
            lang_Node_lang_Var_::accept(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<lang_Node_lang_Var_>(
                    offset_of_field!(lang_Node_lang_Var_, __base),
                )),
                __a0,
            )
        },
    };
}
impl Upcast<lang_Node_lang_Var_> for lang_Var {
    fn upcast(__p: Ptr<lang_Var>) -> Ptr<lang_Node_lang_Var_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<lang_Var> for lang_Node_lang_Var_ {
    fn downcast(__p: Ptr<lang_Node_lang_Var_>) -> Ptr<lang_Var> {
        (__p).map_non_null(|__p| __p.derived_ptr::<lang_Var>(offset_of_field!(lang_Var, __base)))
    }
}
impl Upcast<lang_Expr> for lang_Var {
    fn upcast(__p: Ptr<lang_Var>) -> Ptr<lang_Expr> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<lang_Var> for lang_Expr {
    fn downcast(__p: Ptr<lang_Expr>) -> Ptr<lang_Var> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<lang_Node_lang_Var_>(offset_of_field!(lang_Node_lang_Var_, __base))
                .derived_ptr::<lang_Var>(offset_of_field!(lang_Var, __base))
        })
    }
}
impl Polymorphic for lang_Var {
    fn dynamic_cast<__D: 'static>(__p: Ptr<lang_Var>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl lang_Var {
    fn delete_virtual(__p: Ptr<lang_Var>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl lang_Var {
    fn destroy_virtual(this: LvalueRef<lang_Var>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl lang_Var {
    pub fn constructor_1(this: Ptr<Self>, n: ParameterObject<Vec<i8>>) {
        let n = n.as_pointer();
        lang_Node_lang_Var_::constructor_1(field_ptr!(this, __base));
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&lang_Var::__VTABLE_0));
        field!(this, n).write(n.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<lang_Var>>) {
        let _a0 = _a0.const_cast();
        lang_Node_lang_Var_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&lang_Var::__VTABLE_0));
        field!(this, n).write(((*_a0.upgrade().deref()).n).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<lang_Var>) {
        let _a0 = _a0.as_pointer();
        lang_Node_lang_Var_::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&lang_Var::__VTABLE_0));
        field!(this, n).write(field!(_a0, n).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct lang_Bin {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: lang_Node_lang_Bin_,
    #[offset(8)]
    pub op: i8,
    #[offset(16)]
    #[byte_size(8)]
    pub l: std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__,
    #[offset(24)]
    #[byte_size(8)]
    pub r: std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__,
}
impl lang_Bin {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Bin>(c"N4lang3BinE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Bin_>(offset_of_field!(lang_Node_lang_Bin_, __base))
                .derived_ptr::<lang_Bin>(offset_of_field!(lang_Bin, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Bin>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Bin_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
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
                .derived_ptr::<lang_Node_lang_Bin_>(offset_of_field!(lang_Node_lang_Bin_, __base))
                .derived_ptr::<lang_Bin>(offset_of_field!(lang_Bin, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Bin_>(offset_of_field!(lang_Node_lang_Bin_, __base))
                .derived_ptr::<lang_Bin>(offset_of_field!(lang_Bin, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| {
            lang_Node_lang_Bin_::accept(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<lang_Node_lang_Bin_>(
                    offset_of_field!(lang_Node_lang_Bin_, __base),
                )),
                __a0,
            )
        },
    };
}
impl Upcast<lang_Node_lang_Bin_> for lang_Bin {
    fn upcast(__p: Ptr<lang_Bin>) -> Ptr<lang_Node_lang_Bin_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<lang_Bin> for lang_Node_lang_Bin_ {
    fn downcast(__p: Ptr<lang_Node_lang_Bin_>) -> Ptr<lang_Bin> {
        (__p).map_non_null(|__p| __p.derived_ptr::<lang_Bin>(offset_of_field!(lang_Bin, __base)))
    }
}
impl Upcast<lang_Expr> for lang_Bin {
    fn upcast(__p: Ptr<lang_Bin>) -> Ptr<lang_Expr> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<lang_Bin> for lang_Expr {
    fn downcast(__p: Ptr<lang_Expr>) -> Ptr<lang_Bin> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<lang_Node_lang_Bin_>(offset_of_field!(lang_Node_lang_Bin_, __base))
                .derived_ptr::<lang_Bin>(offset_of_field!(lang_Bin, __base))
        })
    }
}
impl Polymorphic for lang_Bin {
    fn dynamic_cast<__D: 'static>(__p: Ptr<lang_Bin>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl lang_Bin {
    fn delete_virtual(__p: Ptr<lang_Bin>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl lang_Bin {
    fn destroy_virtual(this: LvalueRef<lang_Bin>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl lang_Bin {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut op: i8,
        l: ParameterObject<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
        r: ParameterObject<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
    ) {
        let l = l.as_pointer();
        let r = r.as_pointer();
        lang_Node_lang_Bin_::constructor_1(field_ptr!(this, __base));
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&lang_Bin::__VTABLE_0));
        field!(this, op).write(op);
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            field_ptr!(this, l),
            RvalueRef::bind((l).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, l)));
            }
        });
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            field_ptr!(this, r),
            RvalueRef::bind((r).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, r)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<lang_Bin>) {
        let _a0 = _a0.as_pointer();
        lang_Node_lang_Bin_::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&lang_Bin::__VTABLE_0));
        field!(this, op).write({ (*_a0.upgrade().deref()).op });
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            field_ptr!(this, l),
            RvalueRef::bind(field_ptr!(_a0, l)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, l)));
            }
        });
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            field_ptr!(this, r),
            RvalueRef::bind(field_ptr!(_a0, r)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, r)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(move_assign)]
#[byte_size(64)]
pub struct lang_Call {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: lang_Node_lang_Call_,
    #[offset(8)]
    #[byte_size(32)]
    pub f: Vec<i8>,
    #[offset(40)]
    #[byte_size(24)]
    pub args: CxxVector<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
}
impl lang_Call {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Call>(c"N4lang4CallE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Call_>(offset_of_field!(lang_Node_lang_Call_, __base))
                .derived_ptr::<lang_Call>(offset_of_field!(lang_Call, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Call>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Call_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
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
                .derived_ptr::<lang_Node_lang_Call_>(offset_of_field!(lang_Node_lang_Call_, __base))
                .derived_ptr::<lang_Call>(offset_of_field!(lang_Call, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Call_>(offset_of_field!(lang_Node_lang_Call_, __base))
                .derived_ptr::<lang_Call>(offset_of_field!(lang_Call, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| {
            lang_Node_lang_Call_::accept(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<lang_Node_lang_Call_>(
                    offset_of_field!(lang_Node_lang_Call_, __base),
                )),
                __a0,
            )
        },
    };
}
impl Upcast<lang_Node_lang_Call_> for lang_Call {
    fn upcast(__p: Ptr<lang_Call>) -> Ptr<lang_Node_lang_Call_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<lang_Call> for lang_Node_lang_Call_ {
    fn downcast(__p: Ptr<lang_Node_lang_Call_>) -> Ptr<lang_Call> {
        (__p).map_non_null(|__p| __p.derived_ptr::<lang_Call>(offset_of_field!(lang_Call, __base)))
    }
}
impl Upcast<lang_Expr> for lang_Call {
    fn upcast(__p: Ptr<lang_Call>) -> Ptr<lang_Expr> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<lang_Call> for lang_Expr {
    fn downcast(__p: Ptr<lang_Expr>) -> Ptr<lang_Call> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<lang_Node_lang_Call_>(offset_of_field!(lang_Node_lang_Call_, __base))
                .derived_ptr::<lang_Call>(offset_of_field!(lang_Call, __base))
        })
    }
}
impl Polymorphic for lang_Call {
    fn dynamic_cast<__D: 'static>(__p: Ptr<lang_Call>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl lang_Call {
    fn delete_virtual(__p: Ptr<lang_Call>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl lang_Call {
    fn destroy_virtual(this: LvalueRef<lang_Call>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl lang_Call {
    pub fn constructor_1(
        this: Ptr<Self>,
        f: ParameterObject<Vec<i8>>,
        a: ParameterObject<CxxVector<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>>,
    ) {
        let f = f.as_pointer();
        let a = a.as_pointer();
        lang_Node_lang_Call_::constructor_1(field_ptr!(this, __base));
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&lang_Call::__VTABLE_0));
        field!(this, f).write(f.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f)));
            }
        });
        CxxVector::construct((field_ptr!(this, args)), (((a).clone()).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, args)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<lang_Call>) {
        let _a0 = _a0.as_pointer();
        lang_Node_lang_Call_::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&lang_Call::__VTABLE_0));
        field!(this, f).write(field!(_a0, f).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f)));
            }
        });
        CxxVector::construct(
            (field_ptr!(this, args)),
            ((field_ptr!(_a0, args)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, args)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(move_assign)]
#[byte_size(48)]
pub struct lang_Assign {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: lang_Node_lang_Assign_,
    #[offset(8)]
    #[byte_size(32)]
    pub n: Vec<i8>,
    #[offset(40)]
    #[byte_size(8)]
    pub e: std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__,
}
impl lang_Assign {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Assign>(c"N4lang6AssignE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Assign_>(offset_of_field!(
                    lang_Node_lang_Assign_,
                    __base
                ))
                .derived_ptr::<lang_Assign>(offset_of_field!(lang_Assign, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Assign>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Assign_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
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
                .derived_ptr::<lang_Node_lang_Assign_>(offset_of_field!(
                    lang_Node_lang_Assign_,
                    __base
                ))
                .derived_ptr::<lang_Assign>(offset_of_field!(lang_Assign, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<lang_Node_lang_Assign_>(offset_of_field!(
                    lang_Node_lang_Assign_,
                    __base
                ))
                .derived_ptr::<lang_Assign>(offset_of_field!(lang_Assign, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| {
            lang_Node_lang_Assign_::accept(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<lang_Node_lang_Assign_>(
                    offset_of_field!(lang_Node_lang_Assign_, __base),
                )),
                __a0,
            )
        },
    };
}
impl Upcast<lang_Node_lang_Assign_> for lang_Assign {
    fn upcast(__p: Ptr<lang_Assign>) -> Ptr<lang_Node_lang_Assign_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<lang_Assign> for lang_Node_lang_Assign_ {
    fn downcast(__p: Ptr<lang_Node_lang_Assign_>) -> Ptr<lang_Assign> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<lang_Assign>(offset_of_field!(lang_Assign, __base))
        })
    }
}
impl Upcast<lang_Expr> for lang_Assign {
    fn upcast(__p: Ptr<lang_Assign>) -> Ptr<lang_Expr> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<lang_Assign> for lang_Expr {
    fn downcast(__p: Ptr<lang_Expr>) -> Ptr<lang_Assign> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<lang_Node_lang_Assign_>(offset_of_field!(
                lang_Node_lang_Assign_,
                __base
            ))
            .derived_ptr::<lang_Assign>(offset_of_field!(lang_Assign, __base))
        })
    }
}
impl Polymorphic for lang_Assign {
    fn dynamic_cast<__D: 'static>(__p: Ptr<lang_Assign>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl lang_Assign {
    fn delete_virtual(__p: Ptr<lang_Assign>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl lang_Assign {
    fn destroy_virtual(this: LvalueRef<lang_Assign>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl lang_Assign {
    pub fn constructor_1(
        this: Ptr<Self>,
        n: ParameterObject<Vec<i8>>,
        e: ParameterObject<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
    ) {
        let n = n.as_pointer();
        let e = e.as_pointer();
        lang_Node_lang_Assign_::constructor_1(field_ptr!(this, __base));
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&lang_Assign::__VTABLE_0));
        field!(this, n).write(n.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
            }
        });
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            field_ptr!(this, e),
            RvalueRef::bind((e).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, e)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<lang_Assign>) {
        let _a0 = _a0.as_pointer();
        lang_Node_lang_Assign_::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&lang_Assign::__VTABLE_0));
        field!(this, n).write(field!(_a0, n).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
            }
        });
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            field_ptr!(this, e),
            RvalueRef::bind(field_ptr!(_a0, e)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, e)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(88)]
pub struct lang_Parser {
    #[offset(0)]
    #[byte_size(40)]
    lex_: lang_Lexer,
    #[offset(40)]
    #[byte_size(48)]
    cur_: lang_Token,
}
impl lang_Parser {
    pub fn constructor_1(this: Ptr<Self>, s: LvalueRef<Const<Vec<i8>>>) {
        let s = s.const_cast();
        {
            temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            lang_Lexer::constructor_1(
                field_ptr!(this, lex_),
                ParameterObject::bind(temporary!(
                    __tmp_30 = Rc::new(RefCell::new((*s.upgrade().deref()).clone()))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, lex_)));
            }
        });
        lang_Token::constructor_1(field_ptr!(this, cur_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cur_)));
            }
        });
        ({ lang_Parser::advance(LvalueRef::bind(this.clone())) });
    }
    pub fn parse(
        this: LvalueRef<Self>,
        __return: Ptr<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
    ) {
        let this = this.as_pointer();
        object!(
            e,
            (std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__),
            |e| ({ lang_Parser::expr(LvalueRef::bind(this.clone()), e.clone(), 0,) })
        );
        if (this.with(|__s| __s.cur_.kind) != lang_Tok_End) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<lang_SyntaxError as ZeroInitialization>::zero_init());
                    {
                        temporary!(__tmp_31: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        lang_SyntaxError::constructor_1(
                            __p.clone(),
                            LvalueRef::bind(temporary!(
                                __tmp_31 = Rc::new(RefCell::new({
                                    let mut __tmp2 = ({
                                        let mut __s =
                                            (Ptr::<i8>::from_string_literal(b"unexpected \'"))
                                                .to_c_bytes();
                                        __s.extend_from_slice(
                                            (&(*this.upgrade().deref()).cur_.text),
                                        );
                                        __s
                                    });
                                    __tmp2.pop();
                                    (Ptr::<i8>::from_string_literal(b"\'"))
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                    __tmp2.push(0);
                                    __tmp2
                                }))
                            )),
                            ({ lang_Lexer::pos(LvalueRef::bind(field_ptr!(this, lex_))) }),
                        )
                    };
                    __p
                },
                "SyntaxError",
                [
                    ("N4lang11SyntaxErrorE", |__p| Box::new(__p)),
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
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            __return.clone(),
            RvalueRef::bind(e.as_pointer()),
        );
        return;
    }
    fn prec(op: LvalueRef<Const<Vec<i8>>>) -> i32 {
        let op = op.const_cast();
        p_49_guard.init(||  { let __static: Value<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ > = { let __v: Value<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); { temporary!(__tmp_33: Value<Box<[ (Value<Vec<i8>>, Value<i32>) ]> > = Rc::new(RefCell::new((0..6).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_32: Value<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::constructor_11(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_33 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"=" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new((1 )))) , (Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"+" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new((2 )))) , (Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"-" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new((2 )))) , (Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"*" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new((3 )))) , (Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"/" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new((3 )))) , (Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"^" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new((4 )))) , ] ) ))).decay() ), 6) )))) ) } ;
__v } ; libcc2rs::put_static_value(__static); let _ = p_49.with(|_| ()); });
        let it: Value<
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_,
        > = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::find_55 ( LvalueRef::bind(field_ptr!(p_49.with(|v| v.as_pointer()) , __base) ) , LvalueRef ::bind ( (op ).clone() ) , )
            }),
        ));
        return if {
            temporary!(__tmp_34: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_34 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_22 ( LvalueRef::bind(field_ptr!(p_49.with(|v| v.as_pointer()) , __base) ) , )
                        })
                    ))
                );
                operator_eq_34(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_34.as_pointer()),
                )
            })
        } {
            -1_i32
        } else {
            (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref() ) ).1.borrow())
        };
    }
    fn advance(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_35: Value<lang_Token > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_35,
                    ({
                        lang_Lexer::next(
                            LvalueRef::bind(field_ptr!(this, lex_)),
                            __tmp_35.as_pointer(),
                        )
                    })
                );
                assign!(*field_ptr!(this, cur_) = RvalueRef(__tmp_35))
            })
        };
    }
    fn expr(
        this: LvalueRef<Self>,
        __return: Ptr<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
        mut min: i32,
    ) {
        let this = this.as_pointer();
        object!(
            lhs,
            (std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__),
            |lhs| ({ lang_Parser::unary(LvalueRef::bind(this.clone()), lhs.clone(),) })
        );
        'loop_: while (this.with(|__s| __s.cur_.kind) == lang_Tok_Op)
            && (({
                lang_Parser::prec(LvalueRef::bind(
                    field_ref!(field_ptr!(this, cur_), text).as_pointer(),
                ))
            }) > min)
        {
            let op: Value<Vec<i8>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).cur_.text).clone()));
            let _dtor_op = DestroyGuard::new(&op);
            let mut p: i32 = ({ lang_Parser::prec(LvalueRef::bind(op.as_pointer())) });
            ({ lang_Parser::advance(LvalueRef::bind(this.clone())) });
            let mut right: bool = ((Ptr::<i8>::from_string_literal(b"^")).with_c_str(|__s| {
                (*op.borrow())[..(*op.borrow()).len().saturating_sub(1)] == *__s
            })) || ((Ptr::<i8>::from_string_literal(b"=")).with_c_str(
                |__s| (*op.borrow())[..(*op.borrow()).len().saturating_sub(1)] == *__s,
            ));
            object!(
                rhs,
                (std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__),
                |rhs| ({
                    lang_Parser::expr(
                        LvalueRef::bind(this.clone()),
                        rhs.clone(),
                        if right { (p - 1) } else { p },
                    )
                })
            );
            if (Ptr::<i8>::from_string_literal(b"="))
                .with_c_str(|__s| (*op.borrow())[..(*op.borrow()).len().saturating_sub(1)] == *__s)
            {
                let mut v: Ptr<lang_Var> = {
                    let __p = ({
                        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::get(
                            LvalueRef::bind(lhs.as_pointer()),
                        )
                    });
                    if __p.is_null() {
                        Ptr::<lang_Var>::null()
                    } else {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__cast;
                        __f(__p.clone(), ::std::any::TypeId::of::<lang_Var>())
                            .map_or(Ptr::<lang_Var>::null(), |__r| *__r.downcast().unwrap())
                    }
                };
                if !(!(v).is_null()) {
                    ::libcc2rs::throw(
                        {
                            let __p =
                                Ptr::alloc(<lang_SyntaxError as ZeroInitialization>::zero_init());
                            {
                                temporary!(__tmp_36: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                lang_SyntaxError::constructor_1(
                                    __p.clone(),
                                    LvalueRef::bind(temporary!(
                                        __tmp_36 = Rc::new(RefCell::new({
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"cannot assign"))
                                                    .to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        }))
                                    )),
                                    ({ lang_Lexer::pos(LvalueRef::bind(field_ptr!(this, lex_))) }),
                                )
                            };
                            __p
                        },
                        "SyntaxError",
                        [
                            ("N4lang11SyntaxErrorE", |__p| Box::new(__p)),
                            ("St13runtime_error", |__p| {
                                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                            }),
                            ("St9exception", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }))
                            }),
                        ],
                    );
                }
                {
                    temporary!(__tmp_37: Value<std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_37,
                            ({
                                make_unique_40(
                                    __tmp_37.as_pointer(),
                                    LvalueRef::bind(field_ref!(v, n).as_pointer()),
                                    RvalueRef::bind(rhs.as_pointer()),
                                )
                            })
                        );
                        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ :: operator_assign_11_struct_lang_Assign_struct_std_default_delete_struct_lang_Assign_ ( LvalueRef::bind(lhs .as_pointer() ) , RvalueRef ::bind ( __tmp_37.as_pointer() ) , )
                    })
                };
            } else {
                {
                    temporary!(__tmp_38: Value<std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_38,
                            ({
                                make_unique_41(
                                    __tmp_38.as_pointer(),
                                    LvalueRef::bind(op.decay().offset(0_usize)),
                                    RvalueRef::bind(lhs.as_pointer()),
                                    RvalueRef::bind(rhs.as_pointer()),
                                )
                            })
                        );
                        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ :: operator_assign_11_struct_lang_Bin_struct_std_default_delete_struct_lang_Bin_ ( LvalueRef::bind(lhs .as_pointer() ) , RvalueRef ::bind ( __tmp_38.as_pointer() ) , )
                    })
                };
            }
        }
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            __return.clone(),
            RvalueRef::bind(lhs.as_pointer()),
        );
        return;
    }
    fn unary(
        this: LvalueRef<Self>,
        __return: Ptr<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
    ) {
        let this = this.as_pointer();
        if (this.with(|__s| __s.cur_.kind) == lang_Tok_Op)
            && ((Ptr::<i8>::from_string_literal(b"-")).with_c_str(|__s| {
                ((*this.upgrade().deref()).cur_.text)[..((*this.upgrade().deref()).cur_.text)
                    .len()
                    .saturating_sub(1)]
                    == *__s
            }))
        {
            ({ lang_Parser::advance(LvalueRef::bind(this.clone())) });
            {
                temporary!(__tmp_40: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_42: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_41: Value<std_unique_ptr_lang_Num__std_default_delete_lang_Num__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_43: Value<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_39: Value<std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_7_1(
                    __return.clone(),
                    RvalueRef::bind(temporary!(
                        __tmp_39,
                        ({
                            temporary!(__tmp_40 = Rc::new(RefCell::new(('-' as i8))));
                            temporary!(
                                __tmp_41,
                                ({
                                    temporary!(__tmp_42 = Rc::new(RefCell::new(0)));
                                    make_unique_42(
                                        __tmp_41.as_pointer(),
                                        RvalueRef::bind(__tmp_42.as_pointer()),
                                    )
                                })
                            );
                            temporary!(
                                __tmp_43,
                                ({
                                    lang_Parser::expr(
                                        LvalueRef::bind(this.clone()),
                                        __tmp_43.as_pointer(),
                                        3,
                                    )
                                })
                            );
                            make_unique_43(
                                __tmp_39.as_pointer(),
                                RvalueRef::bind(__tmp_40.as_pointer()),
                                RvalueRef::bind(__tmp_41.as_pointer()),
                                RvalueRef::bind(__tmp_43.as_pointer()),
                            )
                        })
                    )),
                )
            };
            return;
        }
        ({ lang_Parser::primary(LvalueRef::bind(this.clone()), __return.clone()) });
        return;
    }
    fn primary(
        this: LvalueRef<Self>,
        __return: Ptr<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
    ) {
        let this = this.as_pointer();
        let t: Value<lang_Token> = Rc::new(RefCell::new(this.with(|__s| __s.cur_.clone())));
        let _dtor_t = DestroyGuard::new(&t);
        ({ lang_Parser::advance(LvalueRef::bind(this.clone())) });
        switch!(match { (*t.borrow()).kind } {
            __v if __v == lang_Tok_Num => {
                {
                    temporary!(__tmp_44: Value<std_unique_ptr_lang_Num__std_default_delete_lang_Num__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_7_2(
                        __return.clone(),
                        RvalueRef::bind(temporary!(
                            __tmp_44,
                            ({
                                make_unique_44(
                                    __tmp_44.as_pointer(),
                                    LvalueRef::bind(field_ptr!(t.as_pointer(), value)),
                                )
                            })
                        )),
                    )
                };
                return;
            }
            __v if __v == lang_Tok_Id => {
                {
                    if (this.with(|__s| __s.cur_.kind) != lang_Tok_LParen) {
                        {
                            temporary!(__tmp_45: Value<std_unique_ptr_lang_Var__std_default_delete_lang_Var__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_7_3(__return.clone(), RvalueRef::bind(temporary!(__tmp_45, ( { make_unique_45 ( __tmp_45.as_pointer() , LvalueRef ::bind ( field_ref!(t .as_pointer() , text).as_pointer() ) , ) } ) ) ))
                        };
                        return;
                    }
                    ({ lang_Parser::advance(LvalueRef::bind(this.clone())) });
                    object!(
                        args,
                        (CxxVector<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>),
                        |args| CxxVector::construct((args.clone()), ())
                    );
                    if (this.with(|__s| __s.cur_.kind) != lang_Tok_RParen) {
                        'loop_: while true {
                            {
                                temporary!(__tmp_46: Value<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                CxxVector::push_back(
                                    (args.as_pointer()).bind_lvalue(),
                                    (temporary!(
                                        __tmp_46,
                                        ({
                                            lang_Parser::expr(
                                                LvalueRef::bind(this.clone()),
                                                __tmp_46.as_pointer(),
                                                0,
                                            )
                                        })
                                    ))
                                    .bind_rvalue(),
                                )
                            };
                            if (this.with(|__s| __s.cur_.kind) != lang_Tok_Comma) {
                                break;
                            }
                            ({ lang_Parser::advance(LvalueRef::bind(this.clone())) });
                        }
                    }
                    if (this.with(|__s| __s.cur_.kind) != lang_Tok_RParen) {
                        ::libcc2rs::throw(
                            {
                                let __p = Ptr::alloc(
                                    <lang_SyntaxError as ZeroInitialization>::zero_init(),
                                );
                                {
                                    temporary!(__tmp_47: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                    lang_SyntaxError::constructor_1(
                                        __p.clone(),
                                        LvalueRef::bind(temporary!(
                                            __tmp_47 = Rc::new(RefCell::new({
                                                let mut __bytes =
                                                    (Ptr::<i8>::from_string_literal(b"expected )"))
                                                        .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            }))
                                        )),
                                        ({
                                            lang_Lexer::pos(LvalueRef::bind(field_ptr!(this, lex_)))
                                        }),
                                    )
                                };
                                __p
                            },
                            "SyntaxError",
                            [
                                ("N4lang11SyntaxErrorE", |__p| Box::new(__p)),
                                ("St13runtime_error", |__p| {
                                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                                }),
                                ("St9exception", |__p| {
                                    Box::new((__p).map_non_null(|__p| {
                                        field_ptr!(field_ptr!(__p, __base), __base)
                                    }))
                                }),
                            ],
                        );
                    }
                    ({ lang_Parser::advance(LvalueRef::bind(this.clone())) });
                    {
                        temporary!(__tmp_48: Value<std_unique_ptr_lang_Call__std_default_delete_lang_Call__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_7_4(
                            __return.clone(),
                            RvalueRef::bind(temporary!(
                                __tmp_48,
                                ({
                                    make_unique_46(
                                        __tmp_48.as_pointer(),
                                        LvalueRef::bind(
                                            field_ref!(t.as_pointer(), text).as_pointer(),
                                        ),
                                        RvalueRef::bind(args.as_pointer()),
                                    )
                                })
                            )),
                        )
                    };
                    return;
                }
            }
            __v if __v == lang_Tok_LParen => {
                {
                    object!(
                        e,
                        (std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__),
                        |e| ({ lang_Parser::expr(LvalueRef::bind(this.clone()), e.clone(), 0,) })
                    );
                    if (this.with(|__s| __s.cur_.kind) != lang_Tok_RParen) {
                        ::libcc2rs::throw(
                            {
                                let __p = Ptr::alloc(
                                    <lang_SyntaxError as ZeroInitialization>::zero_init(),
                                );
                                {
                                    temporary!(__tmp_49: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                    lang_SyntaxError::constructor_1(
                                        __p.clone(),
                                        LvalueRef::bind(temporary!(
                                            __tmp_49 = Rc::new(RefCell::new({
                                                let mut __bytes =
                                                    (Ptr::<i8>::from_string_literal(b"expected )"))
                                                        .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            }))
                                        )),
                                        ({
                                            lang_Lexer::pos(LvalueRef::bind(field_ptr!(this, lex_)))
                                        }),
                                    )
                                };
                                __p
                            },
                            "SyntaxError",
                            [
                                ("N4lang11SyntaxErrorE", |__p| Box::new(__p)),
                                ("St13runtime_error", |__p| {
                                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                                }),
                                ("St9exception", |__p| {
                                    Box::new((__p).map_non_null(|__p| {
                                        field_ptr!(field_ptr!(__p, __base), __base)
                                    }))
                                }),
                            ],
                        );
                    }
                    ({ lang_Parser::advance(LvalueRef::bind(this.clone())) });
                    std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
                        __return.clone(),
                        RvalueRef::bind(e.as_pointer()),
                    );
                    return;
                }
            }
            _ => {
                ::libcc2rs::throw(
                    {
                        let __p = Ptr::alloc(<lang_SyntaxError as ZeroInitialization>::zero_init());
                        {
                            temporary!(__tmp_50: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            lang_SyntaxError::constructor_1(
                                __p.clone(),
                                LvalueRef::bind(temporary!(
                                    __tmp_50 = Rc::new(RefCell::new({
                                        let mut __bytes = (Ptr::<i8>::from_string_literal(
                                            b"expected an expression",
                                        ))
                                        .to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    }))
                                )),
                                ({ lang_Lexer::pos(LvalueRef::bind(field_ptr!(this, lex_))) }),
                            )
                        };
                        __p
                    },
                    "SyntaxError",
                    [
                        ("N4lang11SyntaxErrorE", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St9exception", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                    ],
                );
            }
        });
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<lang_Parser>) {
        let _a0 = _a0.as_pointer();
        lang_Lexer::constructor_4(
            field_ptr!(this, lex_),
            RvalueRef::bind(field_ptr!(_a0, lex_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, lex_)));
            }
        });
        lang_Token::constructor_3(
            field_ptr!(this, cur_),
            RvalueRef::bind(field_ptr!(_a0, cur_)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cur_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(48)]
pub struct lang_Eval { #[offset(0)] #[byte_size(8)] pub __base : lang_Visitor , #[offset(8)] #[byte_size(8)] pub env : Ptr< std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ > , #[offset(16)] #[byte_size(24)] pub fns : std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ , #[offset(40)] pub out : f64 , }
impl lang_Eval {
    const __VTABLE_0: lang_Visitor_VTable = lang_Visitor_VTable {
        __type: TypeInfo::of::<lang_Eval>(c"N4lang4EvalE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<lang_Eval>(offset_of_field!(lang_Eval, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Eval>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Visitor>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<lang_Eval>(offset_of_field!(lang_Eval, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<lang_Eval>(offset_of_field!(lang_Eval, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        visit_2: |__this, __a0| {
            lang_Eval::visit_3(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<lang_Eval>(offset_of_field!(lang_Eval, __base)),
                ),
                __a0,
            )
        },
        visit_3: |__this, __a0| {
            lang_Eval::visit_4(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<lang_Eval>(offset_of_field!(lang_Eval, __base)),
                ),
                __a0,
            )
        },
        visit_4: |__this, __a0| {
            lang_Eval::visit_5(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<lang_Eval>(offset_of_field!(lang_Eval, __base)),
                ),
                __a0,
            )
        },
        visit_5: |__this, __a0| {
            lang_Eval::visit_6(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<lang_Eval>(offset_of_field!(lang_Eval, __base)),
                ),
                __a0,
            )
        },
        visit_6: |__this, __a0| {
            lang_Eval::visit_7(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<lang_Eval>(offset_of_field!(lang_Eval, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn visit_3_virtual(this: LvalueRef<lang_Eval>, __a0: LvalueRef<Const<lang_Num>>) {
        lang_Visitor::visit_2_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn visit_4_virtual(this: LvalueRef<lang_Eval>, __a0: LvalueRef<Const<lang_Var>>) {
        lang_Visitor::visit_3_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn visit_5_virtual(this: LvalueRef<lang_Eval>, __a0: LvalueRef<Const<lang_Bin>>) {
        lang_Visitor::visit_4_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn visit_6_virtual(this: LvalueRef<lang_Eval>, __a0: LvalueRef<Const<lang_Call>>) {
        lang_Visitor::visit_5_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn visit_7_virtual(this: LvalueRef<lang_Eval>, __a0: LvalueRef<Const<lang_Assign>>) {
        lang_Visitor::visit_6_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<lang_Visitor> for lang_Eval {
    fn upcast(__p: Ptr<lang_Eval>) -> Ptr<lang_Visitor> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<lang_Eval> for lang_Visitor {
    fn downcast(__p: Ptr<lang_Visitor>) -> Ptr<lang_Eval> {
        (__p).map_non_null(|__p| __p.derived_ptr::<lang_Eval>(offset_of_field!(lang_Eval, __base)))
    }
}
impl Polymorphic for lang_Eval {
    fn dynamic_cast<__D: 'static>(__p: Ptr<lang_Eval>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl lang_Eval {
    fn delete_virtual(__p: Ptr<lang_Eval>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl lang_Eval {
    fn destroy_virtual(this: LvalueRef<lang_Eval>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl lang_Eval {
    pub fn constructor_1(
        this: Ptr<Self>,
        e: LvalueRef<std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ >,
    ) {
        let e = e.as_pointer();
        lang_Visitor::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Eval::__VTABLE_0));
        field!(this, env).write((e).clone());
        std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____::constructor_1(field_ptr!(this, fns)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, fns)));
            }
        });
        field!(this, out).write(0_f64);
        {
            temporary!(__tmp_51: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_52: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_52 = Rc::new(RefCell::new(lambda!(
                        Generic,
                        {},
                        |a: LvalueRef<Const<CxxVector<f64>>>| -> f64 {
                            let a = a.const_cast();
                            let mut m: f64 = (({
                                throwing_vector_at_50(LvalueRef::bind((a).clone()), 0_usize)
                            })
                            .const_cast()
                            .read());
                            {
                                let __begin1: Value<RandomAccessIterator<f64>> =
                                    Rc::new(RefCell::new((*a.upgrade().deref()).begin()));
                                let __end1: Value<RandomAccessIterator<f64>> =
                                    Rc::new(RefCell::new((*a.upgrade().deref()).end()));
                                'loop_: for _ in Iterator::new(
                                    (__begin1.as_pointer()).bind_lvalue(),
                                    (__end1.as_pointer()).bind_lvalue_const(),
                                ) {
                                    let mut x: f64 = ((Indirection::indirection(
                                        (__begin1.as_pointer()).bind_lvalue_const(),
                                    ))
                                    .const_cast()
                                    .read());
                                    m = libcc2rs::max((m), (x));
                                }
                            }
                            return m;
                        }
                    )))
                );
                std_function_double__const_std_vector_double__std_allocator_double___ref__ :: operator_assign_10_class__lambda_at_program_expression_parser_cpp_214_18__0 ( LvalueRef::bind((( { temporary!(__tmp_51 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"max" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ :: operator_index_4 ( LvalueRef::bind(field_ptr!(this , fns) ) , RvalueRef ::bind ( __tmp_51.as_pointer() ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( __tmp_52.as_pointer() ) , )
            })
        };
        {
            temporary!(__tmp_53: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_54: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_54 = Rc::new(RefCell::new(lambda!(
                        Generic,
                        {},
                        |a: LvalueRef<Const<CxxVector<f64>>>| -> f64 {
                            let a = a.const_cast();
                            return (({
                                throwing_vector_at_50(LvalueRef::bind((a).clone()), 0_usize)
                            })
                            .const_cast()
                            .read())
                            .sqrt();
                        }
                    )))
                );
                std_function_double__const_std_vector_double__std_allocator_double___ref__ :: operator_assign_10_class__lambda_at_program_expression_parser_cpp_220_19__0 ( LvalueRef::bind((( { temporary!(__tmp_53 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"sqrt" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ :: operator_index_4 ( LvalueRef::bind(field_ptr!(this , fns) ) , RvalueRef ::bind ( __tmp_53.as_pointer() ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( __tmp_54.as_pointer() ) , )
            })
        };
    }
    pub fn eval(this: LvalueRef<Self>, e: LvalueRef<Const<lang_Expr>>) -> f64 {
        let this = this.as_pointer();
        let e = e.const_cast();
        ({
            lang_Expr::accept_virtual(
                LvalueRef::bind((e).clone()),
                LvalueRef::bind(field_ptr!(this, __base)),
            )
        });
        return this.with(|__s| __s.out);
    }
    pub fn visit_3(this: LvalueRef<Self>, n: LvalueRef<Const<lang_Num>>) {
        let this = this.as_pointer();
        let n = n.const_cast();
        field!(this, out).write(n.with(|__s| __s.v));
    }
    pub fn visit_4(this: LvalueRef<Self>, v: LvalueRef<Const<lang_Var>>) {
        let this = this.as_pointer();
        let v = v.const_cast();
        let it: Value<
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_,
        > = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::find_54 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . env .clone()) , __base) ) , LvalueRef ::bind ( field_ref!(v , n).as_pointer() ) , )
            }),
        ));
        if {
            temporary!(__tmp_55: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_55 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::end_21 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . env .clone()) , __base) ) , )
                        })
                    ))
                );
                operator_eq_35(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_55.as_pointer()),
                )
            })
        } {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_out_of_range as ZeroInitialization>::zero_init());
                    {
                        temporary!(__tmp_56: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        std_out_of_range::constructor_1(
                            __p.clone(),
                            LvalueRef::bind(temporary!(
                                __tmp_56 = Rc::new(RefCell::new({
                                    let mut __s = (Ptr::<i8>::from_string_literal(b"undefined "))
                                        .to_c_bytes();
                                    __s.extend_from_slice((&(*v.upgrade().deref()).n));
                                    __s
                                }))
                            )),
                        )
                    };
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
        let __rhs = (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref() ) ).1.borrow()) ;
        field!(this, out).write(__rhs);
    }
    pub fn visit_5(this: LvalueRef<Self>, b: LvalueRef<Const<lang_Bin>>) {
        let this = this.as_pointer();
        let b = b.const_cast();
        let mut l: f64 = ({
            lang_Eval::eval(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(
                    ({
                        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::operator_deref(
                            LvalueRef::bind(field_ptr!(b, l)),
                        )
                    })
                    .as_pointer(),
                ),
            )
        });
        let mut r: f64 = ({
            lang_Eval::eval(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(
                    ({
                        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::operator_deref(
                            LvalueRef::bind(field_ptr!(b, r)),
                        )
                    })
                    .as_pointer(),
                ),
            )
        });
        switch!(match (b.with(|__s| __s.op) as i32) {
            __v if __v == (('+' as i8) as i32) => {
                field!(this, out).write((l + r));
                break;
            }
            __v if __v == (('-' as i8) as i32) => {
                field!(this, out).write((l - r));
                break;
            }
            __v if __v == (('*' as i8) as i32) => {
                field!(this, out).write((l * r));
                break;
            }
            __v if __v == (('/' as i8) as i32) => {
                if (r == 0_f64) {
                    ::libcc2rs::throw(
                        {
                            let __p =
                                Ptr::alloc(<std_domain_error as ZeroInitialization>::zero_init());
                            std_domain_error::constructor_2(
                                __p.clone(),
                                Ptr::<i8>::from_string_literal(b"division by zero"),
                            );
                            __p
                        },
                        "std::domain_error",
                        [
                            ("St12domain_error", |__p| Box::new(__p)),
                            ("St11logic_error", |__p| {
                                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                            }),
                            ("St9exception", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }))
                            }),
                        ],
                    );
                }
                field!(this, out).write((l / r));
                break;
            }
            __v if __v == (('^' as i8) as i32) => {
                let __rhs = (l).powf((r));
                field!(this, out).write(__rhs);
            }
            _ => {}
        });
    }
    pub fn visit_6(this: LvalueRef<Self>, c: LvalueRef<Const<lang_Call>>) {
        let this = this.as_pointer();
        let c = c.const_cast();
        object!(a, (CxxVector<f64>), |a| CxxVector::construct(
            (a.clone()),
            ()
        ));
        ({
            throwing_vector_reserve_51(LvalueRef::bind(a.as_pointer()), {
                ((*c.upgrade().deref()).args).size()
            })
        });
        {
            let __begin2: Value<
                RandomAccessIterator<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
            > = Rc::new(RefCell::new(((*c.upgrade().deref()).args).begin()));
            let __end2: Value<
                RandomAccessIterator<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
            > = Rc::new(RefCell::new(((*c.upgrade().deref()).args).end()));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let x: Ptr<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__> =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .const_cast();
                CxxVector::push_back(
                    (a.as_pointer()).bind_lvalue(),
                    ({
                        lang_Eval::eval ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ :: operator_deref ( LvalueRef::bind((x ).clone()) , ) } ) ).as_pointer() ) , )
                    }),
                );
            }
        }
        let f : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::find_54 ( LvalueRef::bind(field_ptr!(field_ptr!(this , fns) , __base) ) , LvalueRef ::bind ( field_ref!(c , f).as_pointer() ) , ) } ) )) ;
        if {
            temporary!(__tmp_57: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_57 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::end_21 ( LvalueRef::bind(field_ptr!(field_ptr!(this , fns) , __base) ) , )
                        })
                    ))
                );
                operator_eq_36(
                    LvalueRef::bind(f.as_pointer()),
                    LvalueRef::bind(__tmp_57.as_pointer()),
                )
            })
        } {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_out_of_range as ZeroInitialization>::zero_init());
                    {
                        temporary!(__tmp_58: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        std_out_of_range::constructor_1(
                            __p.clone(),
                            LvalueRef::bind(temporary!(
                                __tmp_58 = Rc::new(RefCell::new({
                                    let mut __s = (Ptr::<i8>::from_string_literal(b"no function "))
                                        .to_c_bytes();
                                    __s.extend_from_slice((&(*c.upgrade().deref()).f));
                                    __s
                                }))
                            )),
                        )
                    };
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
        let __rhs = ({
            std_function_double__const_std_vector_double__std_allocator_double___ref__ :: operator_call ( LvalueRef::bind({ (( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ :: operator_arrow ( LvalueRef::bind(f .as_pointer() ) , ) } ) .upgrade().deref() ) ).1 .as_pointer()  }) , LvalueRef ::bind ( a .as_pointer() ) , )
        });
        field!(this, out).write(__rhs);
    }
    pub fn visit_7(this: LvalueRef<Self>, a: LvalueRef<Const<lang_Assign>>) {
        let this = this.as_pointer();
        let a = a.const_cast();
        let __rhs = ({
            lang_Eval::eval(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(
                    ({
                        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::operator_deref(
                            LvalueRef::bind(field_ptr!(a, e)),
                        )
                    })
                    .as_pointer(),
                ),
            )
        });
        (( { std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ :: operator_index_3 ( LvalueRef::bind((this .with(|__s| __s . env .clone()) ).clone()) , LvalueRef ::bind ( field_ref!(a , n).as_pointer() ) , ) } ) ).as_pointer() .write( __rhs ) ;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<lang_Eval>>) {
        let _a0 = _a0.const_cast();
        lang_Visitor::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Eval::__VTABLE_0));
        field!(this, env).write((_a0.with(|__s| __s.env.clone())).clone());
        std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____::constructor_3(field_ptr!(this, fns), LvalueRef::bind(field_ptr!(_a0 , fns) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, fns)));
            }
        });
        field!(this, out).write(_a0.with(|__s| __s.out));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<lang_Eval>) {
        let _a0 = _a0.as_pointer();
        lang_Visitor::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Eval::__VTABLE_0));
        field!(this, env).write(({ (*_a0.upgrade().deref()).env.clone() }).clone());
        std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____::constructor_4(field_ptr!(this, fns), RvalueRef::bind(field_ptr!(_a0 , fns) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, fns)));
            }
        });
        field!(this, out).write({ (*_a0.upgrade().deref()).out });
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(move_assign)]
#[byte_size(384)]
pub struct lang_Printer {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: lang_Visitor,
    #[offset(8)]
    #[byte_size(376)]
    pub os: Stream,
}
impl lang_Printer {
    const __VTABLE_0: lang_Visitor_VTable = lang_Visitor_VTable {
        __type: TypeInfo::of::<lang_Printer>(c"N4lang7PrinterE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<lang_Printer>(offset_of_field!(lang_Printer, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Printer>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<lang_Visitor>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<lang_Printer>(offset_of_field!(lang_Printer, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<lang_Printer>(offset_of_field!(lang_Printer, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        visit_2: |__this, __a0| {
            lang_Printer::visit_1(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<lang_Printer>(offset_of_field!(lang_Printer, __base)),
                ),
                __a0,
            )
        },
        visit_3: |__this, __a0| {
            lang_Printer::visit_2(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<lang_Printer>(offset_of_field!(lang_Printer, __base)),
                ),
                __a0,
            )
        },
        visit_4: |__this, __a0| {
            lang_Printer::visit_3(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<lang_Printer>(offset_of_field!(lang_Printer, __base)),
                ),
                __a0,
            )
        },
        visit_5: |__this, __a0| {
            lang_Printer::visit_4(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<lang_Printer>(offset_of_field!(lang_Printer, __base)),
                ),
                __a0,
            )
        },
        visit_6: |__this, __a0| {
            lang_Printer::visit_5(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<lang_Printer>(offset_of_field!(lang_Printer, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn visit_1_virtual(this: LvalueRef<lang_Printer>, __a0: LvalueRef<Const<lang_Num>>) {
        lang_Visitor::visit_2_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn visit_2_virtual(this: LvalueRef<lang_Printer>, __a0: LvalueRef<Const<lang_Var>>) {
        lang_Visitor::visit_3_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn visit_3_virtual(this: LvalueRef<lang_Printer>, __a0: LvalueRef<Const<lang_Bin>>) {
        lang_Visitor::visit_4_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn visit_4_virtual(this: LvalueRef<lang_Printer>, __a0: LvalueRef<Const<lang_Call>>) {
        lang_Visitor::visit_5_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn visit_5_virtual(this: LvalueRef<lang_Printer>, __a0: LvalueRef<Const<lang_Assign>>) {
        lang_Visitor::visit_6_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<lang_Visitor> for lang_Printer {
    fn upcast(__p: Ptr<lang_Printer>) -> Ptr<lang_Visitor> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<lang_Printer> for lang_Visitor {
    fn downcast(__p: Ptr<lang_Visitor>) -> Ptr<lang_Printer> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<lang_Printer>(offset_of_field!(lang_Printer, __base))
        })
    }
}
impl Polymorphic for lang_Printer {
    fn dynamic_cast<__D: 'static>(__p: Ptr<lang_Printer>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl lang_Printer {
    fn delete_virtual(__p: Ptr<lang_Printer>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl lang_Printer {
    fn destroy_virtual(this: LvalueRef<lang_Printer>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl lang_Printer {
    pub fn visit_1(this: LvalueRef<Self>, n: LvalueRef<Const<lang_Num>>) {
        let this = this.as_pointer();
        let n = n.const_cast();
        {
            let mut __tmp_59 = { n.with(|__s| __s.v) };
            field!(this, os).with_mut(|__v: &mut Stream| __v.put((__tmp_59)));
        };
    }
    pub fn visit_2(this: LvalueRef<Self>, v: LvalueRef<Const<lang_Var>>) {
        let this = this.as_pointer();
        let v = v.const_cast();
        {
            let mut __tmp_60 = { v.with(|__s| __s.n.clone()) };
            field!(this, os).with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_60))));
        };
    }
    pub fn visit_3(this: LvalueRef<Self>, b: LvalueRef<Const<lang_Bin>>) {
        let this = this.as_pointer();
        let b = b.const_cast();
        {
            {
                {
                    field!(this, os).with_mut(|__v: &mut Stream| __v.put(('(' as i8)));
                };
                {
                    let mut __tmp_61 = { b.with(|__s| __s.op) };
                    field!(this, os).with_mut(|__v: &mut Stream| __v.put((__tmp_61)));
                }
            };
            {
                field!(this, os).with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
            }
        };
        ({
            lang_Expr::accept_virtual(
                LvalueRef::bind(
                    ({
                        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::operator_arrow(
                            LvalueRef::bind(field_ptr!(b, l)),
                        )
                    }),
                ),
                LvalueRef::bind(field_ptr!(this, __base)),
            )
        });
        {
            field!(this, os).with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
        };
        ({
            lang_Expr::accept_virtual(
                LvalueRef::bind(
                    ({
                        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::operator_arrow(
                            LvalueRef::bind(field_ptr!(b, r)),
                        )
                    }),
                ),
                LvalueRef::bind(field_ptr!(this, __base)),
            )
        });
        {
            field!(this, os).with_mut(|__v: &mut Stream| __v.put((')' as i8)));
        };
    }
    pub fn visit_4(this: LvalueRef<Self>, c: LvalueRef<Const<lang_Call>>) {
        let this = this.as_pointer();
        let c = c.const_cast();
        {
            {
                let mut __tmp_62 = { c.with(|__s| __s.f.clone()) };
                field!(this, os)
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_62))));
            };
            {
                field!(this, os).with_mut(|__v: &mut Stream| __v.put(('[' as i8)));
            }
        };
        let mut sep: Ptr<i8> = Ptr::<i8>::from_string_literal(b"");
        {
            let __begin2: Value<
                RandomAccessIterator<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
            > = Rc::new(RefCell::new(((*c.upgrade().deref()).args).begin()));
            let __end2: Value<
                RandomAccessIterator<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
            > = Rc::new(RefCell::new(((*c.upgrade().deref()).args).end()));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let a: Ptr<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__> =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .const_cast();
                {
                    let __bytes = (sep).to_c_u8_bytes();
                    field!(this, os).with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                ({
                    lang_Expr::accept_virtual(
                        LvalueRef::bind(
                            ({
                                std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ :: operator_arrow ( LvalueRef::bind((a ).clone()) , )
                            }),
                        ),
                        LvalueRef::bind(field_ptr!(this, __base)),
                    )
                });
                sep = Ptr::<i8>::from_string_literal(b", ");
            }
        }
        {
            field!(this, os).with_mut(|__v: &mut Stream| __v.put((']' as i8)));
        };
    }
    pub fn visit_5(this: LvalueRef<Self>, a: LvalueRef<Const<lang_Assign>>) {
        let this = this.as_pointer();
        let a = a.const_cast();
        {
            {
                let mut __tmp_63 = { a.with(|__s| __s.n.clone()) };
                field!(this, os)
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_63))));
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b" := ")).to_c_u8_bytes();
                field!(this, os).with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
        ({
            lang_Expr::accept_virtual(
                LvalueRef::bind(
                    ({
                        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::operator_arrow(
                            LvalueRef::bind(field_ptr!(a, e)),
                        )
                    }),
                ),
                LvalueRef::bind(field_ptr!(this, __base)),
            )
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<lang_Printer>) {
        let _a0 = _a0.as_pointer();
        lang_Visitor::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Printer::__VTABLE_0));
        field!(this, os).write(field!(_a0, os).with_mut(|__v: &mut Stream| __v.take()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, os)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        lang_Visitor::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&lang_Printer::__VTABLE_0));
        field!(this, os).write(Stream::from_bytes(Vec::new(), Stream::OUT));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, os)));
            }
        });
    }
}
libcc2rs::shared_static!(
    static p_49 : Value<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ > = { let __static: Value<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ > = libcc2rs::take_static_value() ; libcc2rs::register_static_destructor(|| Destructible::destroy(ReferenceBinding::bind_lvalue(p_49.with(Value::clone).as_pointer()))); __static } ;
);
static p_49_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(env, (std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ ), |env| { temporary!(__tmp_65: Value<Box<[ (Value<Vec<i8>>, Value<f64>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_64: Value<CxxInitializerList<(Value<Vec<i8>>, Value<f64>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___::constructor_11(env.clone(), ParameterObject::bind(temporary!(__tmp_64 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_65 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"pi" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new((3.14159_f64 )))) , ] ) ))).decay() ), 1) )))) )  });
    {
        temporary!(__tmp_67: Value<Box<[ Ptr< i8 > ]> > = Rc::new(RefCell::new((0..11).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_66: Value<CxxInitializerList<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<Ptr<i8>>> = temporary!(
            __tmp_66 = Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(
                    __tmp_67 = Rc::new(RefCell::new(Box::<[_]>::from([
                        Ptr::<i8>::from_string_literal(b"1 + 2 * 3"),
                        Ptr::<i8>::from_string_literal(b"x = y = 2 ^ 3 ^ 2 / 4"),
                        Ptr::<i8>::from_string_literal(b"max(x, 3, -y) - sqrt(16)"),
                        Ptr::<i8>::from_string_literal(b"-(2 + pi) * 2"),
                        Ptr::<i8>::from_string_literal(b"1 / (x - y)"),
                        Ptr::<i8>::from_string_literal(b"foo + 1"),
                        Ptr::<i8>::from_string_literal(b"bar(1)"),
                        Ptr::<i8>::from_string_literal(b"3 $ 4"),
                        Ptr::<i8>::from_string_literal(b"(1 + 2"),
                        Ptr::<i8>::from_string_literal(b"4 = 5"),
                        Ptr::<i8>::from_string_literal(b"max()"),
                    ])))
                )
                .decay()),
                11
            )))
        );
        let __begin1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new(({ (*__range1.upgrade().deref()).begin() })));
        let __end1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new(({ (*__range1.upgrade().deref()).end() })));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let line: Value<Vec<i8>> = Rc::new(RefCell::new({
                let mut __bytes = ({ ((*__begin1.borrow()).read()) }).to_c_bytes();
                __bytes.push(0);
                __bytes
            }));
            let _dtor_line = DestroyGuard::new(&line);
            {
                {
                    match (
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.with_flags(Stream::LEFT, Stream::ADJUSTFIELD)
                            });
                            libcc2rs::cout()
                        },
                        { SetWidth((26)) },
                    ) {
                        (__tmp_68, mut __tmp_69) => {
                            __tmp_68.with_mut(|__v: &mut Stream| __v.put((__tmp_69)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes((&(*line.borrow()))))
                        });
                    }
                };
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b" => ")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                }
            };
            match ::libcc2rs::catch::<()>(
                &["N4lang11SyntaxErrorE", "St12out_of_range", "St9exception"],
                || {
                    object!(
                        e,
                        (std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__),
                        |e| {
                            temporary!(__tmp_70: Value<lang_Parser > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            ({
                                lang_Parser::parse(
                                    LvalueRef::bind(temporary!(
                                        __tmp_70,
                                        lang_Parser::constructor_1(
                                            __tmp_70.as_pointer(),
                                            LvalueRef::bind(line.as_pointer())
                                        )
                                    )),
                                    e.clone(),
                                )
                            })
                        }
                    );
                    object!(p, lang_Printer::constructor_1());
                    ({
                        lang_Expr::accept_virtual(
                            LvalueRef::bind(
                                ({
                                    std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ :: operator_arrow ( LvalueRef::bind(e .as_pointer() ) , )
                                }),
                            ),
                            LvalueRef::bind(field_ptr!(p.as_pointer(), __base)),
                        )
                    });
                    {
                        {
                            let mut __tmp_71 =
                                { bytes_to_string(((*p.borrow()).os).contents().to_vec()) };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes((&__tmp_71)))
                            });
                        };
                        {
                            let __bytes = (Ptr::<i8>::from_string_literal(b" = ")).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        }
                    };
                    {
                        temporary!(__tmp_75: Value<lang_Eval > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            match (
                                {
                                    let mut __tmp_73 = { SetPrecision((6)) };
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((__tmp_73)));
                                    libcc2rs::cout()
                                },
                                {
                                    ({
                                        lang_Eval::eval ( LvalueRef::bind(temporary!(__tmp_75, lang_Eval::constructor_1(__tmp_75.as_pointer(), LvalueRef::bind(env .as_pointer() )) )) , LvalueRef ::bind ( (( { std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ :: operator_deref ( LvalueRef::bind(e .as_pointer() ) , ) } ) ).as_pointer() ) , )
                                    })
                                },
                            ) {
                                (__tmp_72, mut __tmp_74) => {
                                    __tmp_72.with_mut(|__v: &mut Stream| __v.put((__tmp_74)));
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                            }
                        }
                    };
                    ::libcc2rs::Flow::Next
                },
            ) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    if let Some(__thrown) =
                        __caught.get::<Ptr<lang_SyntaxError>>("N4lang11SyntaxErrorE")
                    {
                        let e: Ptr<lang_SyntaxError> = (__thrown).clone();
                        {
                            match (
                                {
                                    match (
                                        {
                                            let __bytes =
                                                (Ptr::<i8>::from_string_literal(b"syntax error: "))
                                                    .to_c_u8_bytes();
                                            libcc2rs::cout()
                                                .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                            libcc2rs::cout()
                                        },
                                        {
                                            ({
                                                std_runtime_error::what_virtual(LvalueRef::bind(
                                                    field_ptr!(e, __base),
                                                ))
                                            })
                                        },
                                    ) {
                                        (__tmp_77, mut __tmp_78) => {
                                            let __bytes = (__tmp_78).to_c_u8_bytes();
                                            __tmp_77
                                                .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                        }
                                    };
                                    {
                                        let __bytes =
                                            (Ptr::<i8>::from_string_literal(b" [")).to_c_u8_bytes();
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                        libcc2rs::cout()
                                    }
                                },
                                {
                                    (({ lang_SyntaxError::at(LvalueRef::bind((e).clone())) })
                                        as u64)
                                },
                            ) {
                                (__tmp_76, mut __tmp_79) => {
                                    __tmp_76.with_mut(|__v: &mut Stream| __v.put((__tmp_79)));
                                }
                            };
                            {
                                let __bytes =
                                    (Ptr::<i8>::from_string_literal(b"]\n")).to_c_u8_bytes();
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                            }
                        };
                    } else if let Some(__thrown) =
                        __caught.get::<Ptr<std_out_of_range>>("St12out_of_range")
                    {
                        let e: Ptr<std_out_of_range> = (__thrown).clone();
                        {
                            let __bytes =
                                (Ptr::<i8>::from_string_literal(b"range\n")).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        };
                    } else if let Some(__thrown) =
                        __caught.get::<Ptr<std_exception>>("St9exception")
                    {
                        let e: Ptr<std_exception> = (__thrown).clone();
                        {
                            match (
                                {
                                    let __bytes = (Ptr::<i8>::from_string_literal(b"error: "))
                                        .to_c_u8_bytes();
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                    libcc2rs::cout()
                                },
                                { ({ std_exception::what_virtual(LvalueRef::bind((e).clone())) }) },
                            ) {
                                (__tmp_80, mut __tmp_81) => {
                                    let __bytes = (__tmp_81).to_c_u8_bytes();
                                    __tmp_80.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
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
        }
    }
    {
        let __begin1: Value<
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_,
        > = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::begin_18 ( LvalueRef::bind(field_ptr!(env .as_pointer() , __base) ) , )
            }),
        ));
        let __end1: Value<
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_,
        > = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::end_21 ( LvalueRef::bind(field_ptr!(env .as_pointer() , __base) ) , )
            }),
        ));
        'loop_: while ({
            operator_ne_37(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let __decomp_52 : Ptr< (Value<Vec<i8>>, Value<f64>) > = (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).as_pointer() ;
                let k: Ptr<Vec<i8>> = ({
                    (*__decomp_52.upgrade().deref())
                        .get_value::<0>()
                        .as_pointer()
                });
                let v: Ptr<f64> = ({
                    (*__decomp_52.upgrade().deref())
                        .get_value::<1>()
                        .as_pointer()
                });
                {
                    {
                        {
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                    __v.put_str(&string_bytes((&(*k.upgrade().deref()))))
                                });
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('=' as i8)));
                            }
                        };
                        {
                            let mut __tmp_82 = { (v.read()) };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_82)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((';' as i8)));
                    }
                };
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
    0
}
pub fn type_info_of_1(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        ({ throwing___throw_bad_typeid_55() });
    }
    {
        let mut node: Ptr<Node_53> = (*first_54.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_53 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_54.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_54.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_54.with(Value::clone).borrow()), info));
}
pub fn throwing___throw_invalid_argument_56(mut what: Ptr<i8>) {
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
pub fn throwing___throw_out_of_range_58(mut what: Ptr<i8>) {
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
pub fn throwing___throw_bad_typeid_55() {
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
pub fn throwing___throw_bad_function_call_0() {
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
pub fn stod_48(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>) -> f64 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = (string.decay());
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = (libcc2rs::cpp2rust_errno().read());
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: f64 = libcc2rs::c_strtod(((begin).clone()), (after.as_pointer()));
    if ({ (*after.borrow()).clone() } == { (begin).clone() }) {
        ({ throwing___throw_invalid_argument_56(Ptr::<i8>::from_string_literal(b"stod")) });
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) {
        ({ throwing___throw_out_of_range_58(Ptr::<i8>::from_string_literal(b"stod")) });
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ ((((*after.borrow()).clone() - (begin).clone()) as i64) as usize) });
    }
    return value;
}
pub fn check_position_59(self_: LvalueRef<Const<Vec<i8>>>, mut pos: usize, mut name: Ptr<i8>) {
    let self_ = self_.const_cast();
    if ({ pos } > { ((*self_.upgrade().deref()).len() - 1) }) {
        {
            temporary!(__tmp_84: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_85: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_83: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                throwing___throw_out_of_range_58(
                    (temporary!(
                        __tmp_83 = Rc::new(RefCell::new(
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
                                                    __tmp_84 = Rc::new(RefCell::new(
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
                                            __tmp_85 = Rc::new(RefCell::new(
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
pub fn throwing_basic_string_substr_47(
    __return: Ptr<Vec<i8>>,
    self_: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    mut n: usize,
) {
    let self_ = self_.const_cast();
    ({
        check_position_59(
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
pub fn throwing_vector_at_50(
    self_: LvalueRef<Const<CxxVector<f64>>>,
    mut n: usize,
) -> LvalueRef<Const<f64>> {
    let self_ = self_.const_cast();
    if ({ n } >= { (*self_.upgrade().deref()).size() }) {
        {
            temporary!(__tmp_87: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_88: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_86: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                throwing___throw_out_of_range_58(
                    (temporary!(
                        __tmp_86 = Rc::new(RefCell::new(
                            ({
                                let mut __tmp2 = ({
                                    let mut __s = ({
                                        let mut __tmp2 = ({
                                            let mut __s = (Ptr::<i8>::from_string_literal(
                                                b"vector::_M_range_check: __n (which is ",
                                            ))
                                            .to_c_bytes();
                                            __s.extend_from_slice(
                                                (&(*temporary!(
                                                    __tmp_87 = Rc::new(RefCell::new(
                                                        (n as u64)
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
                                                .deref())),
                                            );
                                            __s
                                        });
                                        __tmp2.pop();
                                        (Ptr::<i8>::from_string_literal(
                                            b") >= this->size() (which is ",
                                        ))
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                        __tmp2.push(0);
                                        __tmp2
                                    });
                                    __s.append_chars(
                                        (*temporary!(
                                            __tmp_88 = Rc::new(RefCell::new(
                                                ({ (((*self_.upgrade().deref()).size()) as u64) })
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
    return LvalueRef::bind(({ (*self_.upgrade().deref()).element((n)) }));
}
pub fn throwing_vector_reserve_51(self_: LvalueRef<CxxVector<f64>>, mut n: usize) {
    let self_ = self_.as_pointer();
    if ({ n } > { (*self_.upgrade().deref()).max_size() }) {
        ({ throwing___throw_length_error_57(Ptr::<i8>::from_string_literal(b"vector::reserve")) });
    }
    CxxVector::reserve(((self_).clone()).bind_lvalue(), (n));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_53 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_53>,
}
libcc2rs::shared_static!(
    static first_54: Value<Ptr<Node_53>> = Rc::new(RefCell::new(Ptr::<Node_53>::null()));
);
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<std_function_double__const_std_vector_double__std_allocator_double___ref__>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_
{
    type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<f64>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<f64>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_function_double__const_std_vector_double__std_allocator_double___ref__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_function_double__const_std_vector_double__std_allocator_double___ref__::constructor_3(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_function_double__const_std_vector_double__std_allocator_double___ref__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_function_double__const_std_vector_double__std_allocator_double___ref__::constructor_4(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_function_double__const_std_vector_double__std_allocator_double___ref__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_function_double__const_std_vector_double__std_allocator_double___ref__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_function_double__const_std_vector_double__std_allocator_double___ref__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_function_double__const_std_vector_double__std_allocator_double___ref__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_lang_Call__std_default_delete_lang_Call__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_lang_Call__std_default_delete_lang_Call__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_lang_Num__std_default_delete_lang_Num__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_lang_Num__std_default_delete_lang_Num__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_lang_Var__std_default_delete_lang_Var__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_lang_Var__std_default_delete_lang_Var__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
