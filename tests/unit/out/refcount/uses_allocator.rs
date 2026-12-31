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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<i32>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<i32>, Value<Vec<i8>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<i32>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
pub struct std_piecewise_construct_t {}
libcc2rs::shared_static!(
    pub static piecewise_construct_0: Value<std_piecewise_construct_t> =
        Rc::new(RefCell::new(<std_piecewise_construct_t>::default()));
);
pub fn __invoke_1(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: RvalueRef<std_allocator_arg_t>,
    args_2: LvalueRef<Const<CxxAllocator<i32>>>,
    args_3: RvalueRef<i32>,
) -> Ptr<T> {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    {
        return ({
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(
                    RvalueRef<std_allocator_arg_t>,
                    LvalueRef<Const<CxxAllocator<i32>>>,
                    RvalueRef<i32>,
                ) -> Ptr<T>>(0)
                .call(
                    RvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                    RvalueRef::bind((args_3).clone()),
                )
        });
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
libcc2rs::shared_static!(
    pub static allocator_arg_2: Value<std_allocator_arg_t> =
        Rc::new(RefCell::new(<std_allocator_arg_t>::default()));
);
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_4_1(this: Ptr<Self>, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<CxxAllocator<i32> >>, first: RvalueRef<i32 >, rest: Ptr< i8 > , ) { let allocator = allocator.const_cast(); let first = first.as_pointer(); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_4_1(field_ptr!(this, __base), tag , LvalueRef::bind((allocator ).clone() ), (rest ).clone() ) ;
field!(this, element).write(( { std___cpp2rust_tuple_element_int_::make_1_class_std_allocator_int__int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (first ).clone() ) , ) } ) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(32)] pub __base : std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ , #[offset(32)] pub element : i32 , }
impl Upcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_tuple_elements_2_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tuple_elements_2_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(this, element).write({ (*_a0.upgrade().deref()) . element  } ); } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_4_1(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<CxxAllocator<i32> >>, first: Ptr< i8 > , ) { let allocator = allocator.const_cast(); field!(this, __base).write(<std___cpp2rust_tuple_elements_2_ >::default() ); ( { std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_allocator_char___::make_1_class_std_allocator_int__const_char__ref_arr2arr ( field_ptr!(this, element) , LvalueRef ::bind ( (allocator ).clone() ) , (first ).clone() , ) } ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(32)]
    pub element: Vec<i8>,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_tuple_elements_2_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_tuple_elements_2_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2_ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, element).write(field!(_a0, element).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_2_ {}
impl std___cpp2rust_tuple_elements_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_2_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__int_refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__int_refref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__int_refref_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_refref_> for std___cpp2rust_tuple_elements_1_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_refref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int_refref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int_refref_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int_refref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_1_ {}
impl std___cpp2rust_tuple_elements_1_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_1_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i8>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__char_refref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__char_refref_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__char_refref_>
    for std___cpp2rust_tuple_elements_0__int_refref__char_refref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__char_refref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>
    for std___cpp2rust_tuple_elements_1__char_refref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__char_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_refref__char_refref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__int_refref__char_refref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_refref__char_refref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__char_refref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__char_refref_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_1__char_refref_::constructor_7(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
impl std___cpp2rust_tuple_elements_1__char_refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i8>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__char_refref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i8>,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__char_refref_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__char_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__char_refref_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__char_refref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__char_refref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__char_refref_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_1__char_refref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__char_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
impl
    std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_
{
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std_allocator_arg_t>>,
        rest_2: LvalueRef<Const<CxxAllocator<i32>>>,
        rest_3: RvalueRef<i32>,
    ) {
        let first = first.const_cast();
        let rest_2 = rest_2.const_cast();
        let rest_3 = rest_3.as_pointer();
        std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest_2).clone()),
            RvalueRef::bind((rest_3).clone()),
        );
        field!(this, element).write((*first.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_
{
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_,
    #[offset(0)]
    #[byte_size(1)]
    pub element: std_allocator_arg_t,
}
impl Upcast<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_> for std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ > ) -> Ptr< std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_> for std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_2__int_refref_> for std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ > ) -> Ptr< std___cpp2rust_tuple_elements_2__int_refref_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_> for std___cpp2rust_tuple_elements_2__int_refref_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2__int_refref_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ > ) -> Ptr< std___cpp2rust_tuple_elements_3_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_> for std___cpp2rust_tuple_elements_3_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_3_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_2__int_refref_>(offset_of_field!(std___cpp2rust_tuple_elements_2__int_refref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_, __base))) } }
impl
    std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_
{
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_::constructor_7(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, element).write({ (*_a0.upgrade().deref()).element });
    }
}
impl std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<CxxAllocator<i32>>>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.const_cast();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_2__int_refref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_2__int_refref_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<CxxAllocator<i32>>,
}
impl Upcast<std___cpp2rust_tuple_elements_2__int_refref_>
    for std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__int_refref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_>
    for std___cpp2rust_tuple_elements_2__int_refref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__int_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_>
    for std___cpp2rust_tuple_elements_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_2__int_refref_>(offset_of_field!(std___cpp2rust_tuple_elements_2__int_refref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_, __base)))
    }
}
impl std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_2__int_refref_::constructor_7(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
impl std___cpp2rust_tuple_elements_2__int_refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_3_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_2__int_refref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_3_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_2__int_refref_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__int_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__int_refref_> for std___cpp2rust_tuple_elements_3_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__int_refref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__int_refref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__int_refref_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_2__int_refref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_2__int_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_3_ {}
impl std___cpp2rust_tuple_elements_3_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_3_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub  fn constructor_2_1(this: Ptr<Self>, mut tag: std___cpp2rust_elements_tag , first: LvalueRef<Const<std_piecewise_construct_t >>, rest_2: RvalueRef<std_tuple_int_refref_ >, rest_3: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >, ) { let first = first.const_cast(); let rest_2 = rest_2.as_pointer(); let rest_3 = rest_3.as_pointer(); std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::constructor_2_1(field_ptr!(this, __base), tag , RvalueRef::bind((rest_2 ).clone() ), RvalueRef::bind((rest_3 ).clone() )) ;
field!(this, element).write((*first.upgrade().deref()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(32)]
pub struct std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { #[offset(0)] #[byte_size(32)] pub __base : std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ , #[offset(0)] #[byte_size(1)] pub element : std_piecewise_construct_t , }
impl Upcast<std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ > ) -> Ptr< std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ > ) -> Ptr< std___cpp2rust_tuple_elements_3_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_3_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_3_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__>(offset_of_field!(std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__, __base))) } }
impl std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::constructor_7(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(this, element).write({ (*_a0.upgrade().deref()) . element  } ); } }
impl std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub  fn constructor_2_1(this: Ptr<Self>, mut tag: std___cpp2rust_elements_tag , first: RvalueRef<std_tuple_int_refref_ >, rest: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >, ) { let first = first.as_pointer(); let rest = rest.as_pointer(); std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::constructor_2_1(field_ptr!(this, __base), tag , RvalueRef::bind((rest ).clone() )) ;
std_tuple_int_refref_::constructor_5(field_ptr!(this, element), RvalueRef::bind((first ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(32)]
pub struct std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ , #[offset(24)] #[byte_size(8)] pub element : std_tuple_int_refref_ , }
impl Upcast<std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ > ) -> Ptr< std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ > ) -> Ptr< std___cpp2rust_tuple_elements_3_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_3_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_3_ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__>(offset_of_field!(std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__, __base))) } }
impl std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::constructor_7(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
std_tuple_int_refref_::constructor_5(field_ptr!(this, element), RvalueRef::bind(field_ptr!(_a0 , element) )) ;
} }
impl std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >, ) { let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_3_ >::default() ); std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_::constructor_5(field_ptr!(this, element), RvalueRef::bind((first ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(24)]
pub struct std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_3_,
    #[offset(8)]
    #[byte_size(16)]
    pub element: std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_,
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ > ) -> Ptr< std___cpp2rust_tuple_elements_3_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__> for std___cpp2rust_tuple_elements_3_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_3_ > ) -> Ptr< std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__>(offset_of_field!(std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__, __base))) } }
impl std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_::constructor_5(field_ptr!(this, element), RvalueRef::bind(field_ptr!(_a0 , element) )) ;
} }
impl std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: RvalueRef<i32>,
        rest_3: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let first = first.as_pointer();
        let rest_2 = rest_2.as_pointer();
        let rest_3 = rest_3.const_cast();
        std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest_2).clone()),
            LvalueRef::bind((rest_3).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(24)]
pub struct std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_,
    #[offset(16)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_,
        >,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl
    Downcast<std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_>(offset_of_field!(std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_,
        >,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl
    Downcast<std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_>(offset_of_field!(std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_,
        >,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl
    Downcast<std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_>(offset_of_field!(std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_>(offset_of_field!(std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_, __base)))
    }
}
impl std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_::constructor_7(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
impl std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let first = first.as_pointer();
        let rest = rest.const_cast();
        std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_>(offset_of_field!(std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_, __base)))
    }
}
impl std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
impl std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let first = first.const_cast();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_3_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_3_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<CxxAllocator<i32>>,
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_>
    for std___cpp2rust_tuple_elements_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_ {}
impl std___cpp2rust_tuple_elements_0__const_char_ptr_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<Ptr<i8>>>,
    ) {
        let first = first.const_cast();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__const_char_ptr_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i8>,
}
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__const_char_ptr_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__const_char_ptr_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__const_char_ptr_>
    for std___cpp2rust_tuple_elements_1_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__const_char_ptr_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__const_char_ptr_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__const_char_ptr_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__const_char_ptr_ {}
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_3_1(this: Ptr<Self>, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, ) { let allocator = allocator.const_cast(); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3_1(field_ptr!(this, __base), tag , LvalueRef::bind((allocator ).clone() )) ;
field!(this, element).write(( { std___cpp2rust_tuple_element_int_::make_1_class_std_pmr_polymorphic_allocator_char_ ( LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ); } }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_4_2(this: Ptr<Self>, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, first: RvalueRef<i32 >, rest_3: Ptr< i8 > , rest_4: RvalueRef<std_tuple_const_char_ptr_ >, ) { let allocator = allocator.const_cast(); let first = first.as_pointer(); let rest_4 = rest_4.as_pointer(); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_4_2(field_ptr!(this, __base), tag , LvalueRef::bind((allocator ).clone() ), (rest_3 ).clone() , RvalueRef::bind((rest_4 ).clone() )) ;
field!(this, element).write(( { std___cpp2rust_tuple_element_int_::make_1_class_std_pmr_polymorphic_allocator_char__int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (first ).clone() ) , ) } ) ); } }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_4_3(this: Ptr<Self>, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, first: RvalueRef<i32 >, rest_3: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, rest_4: RvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let allocator = allocator.const_cast(); let first = first.as_pointer(); let rest_3 = rest_3.as_pointer(); let rest_4 = rest_4.as_pointer(); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_4_3(field_ptr!(this, __base), tag , LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((rest_3 ).clone() ), RvalueRef::bind((rest_4 ).clone() )) ;
field!(this, element).write(( { std___cpp2rust_tuple_element_int_::make_1_class_std_pmr_polymorphic_allocator_char__int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (first ).clone() ) , ) } ) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(88)]
pub struct std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { #[offset(0)] #[byte_size(80)] pub __base : std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , #[offset(80)] pub element : i32 , }
impl Upcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > ) -> Ptr< std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>(offset_of_field!(std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > ) -> Ptr< std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > ) -> Ptr< std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>(offset_of_field!(std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > ) -> Ptr< std___cpp2rust_tuple_elements_3_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_3_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_3_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>(offset_of_field!(std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>(offset_of_field!(std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base))) } }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_6(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_6(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(this, element).write(_a0.with(|__s| __s . element ) ); } pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_7(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(this, element).write({ (*_a0.upgrade().deref()) . element  } ); } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_3_1(this: Ptr<Self>, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, ) { let allocator = allocator.const_cast(); std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3_1(field_ptr!(this, __base), tag , LvalueRef::bind((allocator ).clone() )) ;
( { std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_char_ ( field_ptr!(this, element) , LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ;
} }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_4_2(this: Ptr<Self>, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, first: Ptr< i8 > , rest: RvalueRef<std_tuple_const_char_ptr_ >, ) { let allocator = allocator.const_cast(); let rest = rest.as_pointer(); std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_4_2(field_ptr!(this, __base), tag , LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((rest ).clone() )) ;
( { std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_char__const_char__ref_arr4arr ( field_ptr!(this, element) , LvalueRef ::bind ( (allocator ).clone() ) , (first ).clone() , ) } ) ;
} }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_4_3(this: Ptr<Self>, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, first: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, rest: RvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let allocator = allocator.const_cast(); let first = first.as_pointer(); let rest = rest.as_pointer(); std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_4_3(field_ptr!(this, __base), tag , LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((rest ).clone() )) ;
( { std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_char__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( field_ptr!(this, element) , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (first ).clone() ) , ) } ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { #[offset(0)] #[byte_size(40)] pub __base : std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , #[offset(40)] #[byte_size(40)] pub element : std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , }
impl Upcast<std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > ) -> Ptr< std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > ) -> Ptr< std___cpp2rust_tuple_elements_3_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_3_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_3_ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>(offset_of_field!(std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base))) } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_6(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_6(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(field_ptr!(this, element), LvalueRef::bind(field_ptr!(_a0 , element) )) ;
} pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_7(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_4(field_ptr!(this, element), RvalueRef::bind(field_ptr!(_a0 , element) )) ;
} }
impl std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_3_1(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, ) { let allocator = allocator.const_cast(); field!(this, __base).write(<std___cpp2rust_tuple_elements_3_ >::default() ); ( { std___cpp2rust_tuple_element_std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_1_class_std_pmr_polymorphic_allocator_char_ ( field_ptr!(this, element) , LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ;
} }
impl std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_4_2(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, first: RvalueRef<std_tuple_const_char_ptr_ >, ) { let allocator = allocator.const_cast(); let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_3_ >::default() ); ( { std___cpp2rust_tuple_element_std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_1_class_std_pmr_polymorphic_allocator_char__class_std_tuple_const_char_ptr_ ( field_ptr!(this, element) , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (first ).clone() ) , ) } ) ;
} }
impl std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_4_3(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, first: RvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let allocator = allocator.const_cast(); let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_3_ >::default() ); ( { std___cpp2rust_tuple_element_std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_1_class_std_pmr_polymorphic_allocator_char__class_std_tuple_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( field_ptr!(this, element) , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (first ).clone() ) , ) } ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { #[offset(0)] #[byte_size(1)] pub __base : std___cpp2rust_tuple_elements_3_ , #[offset(0)] #[byte_size(40)] pub element : std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , }
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > ) -> Ptr< std___cpp2rust_tuple_elements_3_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tuple_elements_3_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_3_ > ) -> Ptr< std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>(offset_of_field!(std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base))) } }
impl std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_6(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(_a0.with(|__s| __s . __base ) ); std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_4(field_ptr!(this, element), LvalueRef::bind(field_ptr!(_a0 , element) )) ;
} pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_5(field_ptr!(this, element), RvalueRef::bind(field_ptr!(_a0 , element) )) ;
} }
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_3_1(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, ) { let allocator = allocator.const_cast(); field!(this, __base).write(<std___cpp2rust_tuple_elements_1_ >::default() ); ( { std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_char_ ( field_ptr!(this, element) , LvalueRef ::bind ( (allocator ).clone() ) , ) } ) ;
} }
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_4_2(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, first: RvalueRef<Ptr< i8 > >, ) { let allocator = allocator.const_cast(); let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_1_ >::default() ); ( { std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_char__const_char_ptr ( field_ptr!(this, element) , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (first ).clone() ) , ) } ) ;
} }
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_4_3(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, first: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = allocator.const_cast(); let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_1_ >::default() ); ( { std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_char__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( field_ptr!(this, element) , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (first ).clone() ) , ) } ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(40)]
    pub element: std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
}
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > ) -> Ptr< std___cpp2rust_tuple_elements_1_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___> for std___cpp2rust_tuple_elements_1_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base))) } }
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_6(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(_a0.with(|__s| __s . __base ) ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(field_ptr!(this, element), LvalueRef::bind(field_ptr!(_a0 , element) )) ;
} pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_4(field_ptr!(this, element), RvalueRef::bind(field_ptr!(_a0 , element) )) ;
} }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_4_1(this: Ptr<Self>, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, first: RvalueRef<i32 >, rest: Ptr< i8 > , ) { let allocator = allocator.const_cast(); let first = first.as_pointer(); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_4_1(field_ptr!(this, __base), tag , LvalueRef::bind((allocator ).clone() ), (rest ).clone() ) ;
field!(this, element).write(( { std___cpp2rust_tuple_element_int_::make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (first ).clone() ) , ) } ) ); } }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_4_2(this: Ptr<Self>, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, first: RvalueRef<i32 >, rest: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = allocator.const_cast(); let first = first.as_pointer(); let rest = rest.as_pointer(); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_4_2(field_ptr!(this, __base), tag , LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((rest ).clone() )) ;
field!(this, element).write(( { std___cpp2rust_tuple_element_int_::make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (first ).clone() ) , ) } ) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { #[offset(0)] #[byte_size(40)] pub __base : std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , #[offset(40)] pub element : i32 , }
impl Upcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___> for std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > ) -> Ptr< std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>(offset_of_field!(std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > ) -> Ptr< std___cpp2rust_tuple_elements_2_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___> for std___cpp2rust_tuple_elements_2_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>(offset_of_field!(std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base))) } }
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_6(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_6(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(this, element).write(_a0.with(|__s| __s . element ) ); } pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_7(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(this, element).write({ (*_a0.upgrade().deref()) . element  } ); } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_4_1(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, first: Ptr< i8 > , ) { let allocator = allocator.const_cast(); field!(this, __base).write(<std___cpp2rust_tuple_elements_2_ >::default() ); ( { std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_char__ref_arr2arr ( field_ptr!(this, element) , LvalueRef ::bind ( (allocator ).clone() ) , (first ).clone() , ) } ) ;
} }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_4_2(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, first: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = allocator.const_cast(); let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_2_ >::default() ); ( { std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( field_ptr!(this, element) , LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (first ).clone() ) , ) } ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(40)]
    pub element: std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > ) -> Ptr< std___cpp2rust_tuple_elements_2_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___> for std___cpp2rust_tuple_elements_2_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2_ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base))) } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_6(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(_a0.with(|__s| __s . __base ) ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(field_ptr!(this, element), LvalueRef::bind(field_ptr!(_a0 , element) )) ;
} pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_4(field_ptr!(this, element), RvalueRef::bind(field_ptr!(_a0 , element) )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_allocator_char___
{}
impl
    std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub fn make_1_class_std_allocator_int__const_char__ref_arr2arr(
        __return: Ptr<Vec<i8>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        args: Ptr<i8>,
    ) {
        let allocator = allocator.const_cast();
        {
            {
                __return.write({
                    let mut __bytes = (args).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                });
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_element_int_ {}
impl std___cpp2rust_tuple_element_int_ {
    pub fn make_1_class_std_allocator_int__int(
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        {
            return (args.read());
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_pmr_polymorphic_allocator_char__int(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        {
            return (args.read());
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_pmr_polymorphic_allocator_char_(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        {
            return 0_i32;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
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
pub struct std___cpp2rust_tuple_element_std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{}
impl std___cpp2rust_tuple_element_std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub fn make_1_class_std_pmr_polymorphic_allocator_char__class_std_tuple_const_char_ptr_ ( __return: Ptr< std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, args: RvalueRef<std_tuple_const_char_ptr_ >, ) { let allocator = allocator.const_cast(); let args = args.as_pointer(); { { std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_14_1(__return.clone(), allocator_arg_2 .with(|rc| *rc.borrow()) , LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((args ).clone() )) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_char__class_std_tuple_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( __return: Ptr< std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, args: RvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let allocator = allocator.const_cast(); let args = args.as_pointer(); { { std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_14_2(__return.clone(), allocator_arg_2 .with(|rc| *rc.borrow()) , LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((args ).clone() )) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_char_ ( __return: Ptr< std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, ) { let allocator = allocator.const_cast(); { { std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_10_3(__return.clone(), allocator_arg_2 .with(|rc| *rc.borrow()) , LvalueRef::bind((allocator ).clone() )) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{}
impl std___cpp2rust_tuple_element_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub fn make_1_class_std_pmr_polymorphic_allocator_char__const_char_ptr ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, args: RvalueRef<Ptr< i8 > >, ) { let allocator = allocator.const_cast(); let args = args.as_pointer(); { { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__return.clone(), (args.read()) , LvalueRef::bind((allocator ).clone() )) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_char__const_char__ref_arr4arr ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, args : Ptr< i8 > , ) { let allocator = allocator.const_cast(); { { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__return.clone(), (args ).clone() , LvalueRef::bind((allocator ).clone() )) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_char__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, args: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = allocator.const_cast(); let args = args.as_pointer(); { { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_6(__return.clone(), RvalueRef::bind((args ).clone() ), LvalueRef::bind((allocator ).clone() )) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_char_ ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, ) { let allocator = allocator.const_cast(); { { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(__return.clone(), LvalueRef::bind((allocator ).clone() )) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_char__ref_arr2arr ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args : Ptr< i8 > , ) { let allocator = allocator.const_cast(); { { { temporary!(__tmp_0: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__return.clone(), (args ).clone() , LvalueRef::bind(temporary!(__tmp_0, std_pmr_polymorphic_allocator_char_::constructor_4_1(__tmp_0.as_pointer(), LvalueRef::bind((allocator ).clone() )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: Ptr< std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = allocator.const_cast(); let args = args.as_pointer(); { { { temporary!(__tmp_1: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_6(__return.clone(), RvalueRef::bind((args ).clone() ), LvalueRef::bind(temporary!(__tmp_1, std_pmr_polymorphic_allocator_char_::constructor_4_1(__tmp_1.as_pointer(), LvalueRef::bind((allocator ).clone() )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0__1__2_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0__1_ {}
libcc2rs::shared_static!(
    pub static value_3: Value<usize> = Rc::new(RefCell::new(1));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_size_std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{}
pub fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) -> LvalueRef<Vec<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
pub fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >,
) -> LvalueRef<std_allocator_arg_t> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_6(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__const_std_allocator_int__ref__int_refref_>,
) -> LvalueRef<Const<CxxAllocator<i32>>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_7(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__int_refref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_8(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >,
) -> LvalueRef<std_piecewise_construct_t> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_9(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >,
) -> LvalueRef<std_tuple_int_refref_> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_10(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >,
) -> LvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_11(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_refref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_12(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_,
    >,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_13(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_refref__const_std_allocator_int__ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_14(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__const_std_allocator_int__ref_>,
) -> LvalueRef<Const<CxxAllocator<i32>>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_15(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__const_char_ptr_>,
) -> LvalueRef<Ptr<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_16(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_17(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) -> LvalueRef<
    std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___,
> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_18(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_19(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_20(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_21(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_22(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__char_refref_>,
) -> LvalueRef<i8> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_23(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_24(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
) -> LvalueRef<
    Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        mut tag: std_allocator_arg_t,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        values_2: RvalueRef<i32>,
        values_3: Ptr<i8>,
    ) {
        let allocator = allocator.const_cast();
        let values_2 = values_2.as_pointer();
        std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_4_1(field_ptr!(this, __elements), tag , LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((values_2 ).clone() ), (values_3 ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible)]
#[byte_size(40)]
pub struct std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(40)] pub __elements : std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
    }
}
impl std_tuple_int_refref_ {
    pub fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<i32>) {
        let values = values.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_int_refref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref_,
}
impl std_tuple_int_refref_ {
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_tuple_int_refref_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref_::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
}
impl std_tuple_int_refref__char_refref_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<i32>, values_1: RvalueRef<i8>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref__char_refref_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_int_refref__char_refref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
}
impl std_tuple_int_refref__char_refref_ {
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_tuple_int_refref__char_refref_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref__char_refref_::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
}
impl std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: LvalueRef<Const<std_allocator_arg_t>>,
        values_1: LvalueRef<Const<CxxAllocator<i32>>>,
        values_2: RvalueRef<i32>,
    ) {
        let values_0 = values_0.const_cast();
        let values_1 = values_1.const_cast();
        let values_2 = values_2.as_pointer();
        std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , LvalueRef::bind((values_0 ).clone() ), LvalueRef::bind((values_1 ).clone() ), RvalueRef::bind((values_2 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ { #[offset(0)] #[byte_size(16)] pub __elements : std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ , }
impl std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__std_allocator_arg_t__const_std_allocator_int__ref__int_refref_::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
    }
}
impl std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub  fn constructor_3_1(this: Ptr<Self>, values_0: LvalueRef<Const<std_piecewise_construct_t >>, values_1: RvalueRef<std_tuple_int_refref_ >, values_2: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >, ) { let values_0 = values_0.const_cast(); let values_1 = values_1.as_pointer(); let values_2 = values_2.as_pointer(); std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , LvalueRef::bind((values_0 ).clone() ), RvalueRef::bind((values_1 ).clone() ), RvalueRef::bind((values_2 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(32)]
pub struct std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { #[offset(0)] #[byte_size(32)] pub __elements : std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ , }
impl std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tuple_elements_0__std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
} }
impl std_tuple_int_refref__int_refref__const_std_allocator_int__ref_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<i32>,
        values_2: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        let values_2 = values_2.const_cast();
        std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values_0 ).clone() ), RvalueRef::bind((values_1 ).clone() ), LvalueRef::bind((values_2 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(24)]
pub struct std_tuple_int_refref__int_refref__const_std_allocator_int__ref_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __elements:
        std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_,
}
impl std_tuple_int_refref__int_refref__const_std_allocator_int__ref_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_int_refref__int_refref__const_std_allocator_int__ref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref__int_refref__const_std_allocator_int__ref_::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
    }
}
impl std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {
    pub fn constructor_10_3(
        this: Ptr<Self>,
        mut tag: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) {
        let allocator = allocator.const_cast();
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_3_1(field_ptr!(this, __elements), tag , LvalueRef::bind((allocator ).clone() )) ;
    }
}
impl std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {
    pub fn constructor_14_1(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
        other: RvalueRef<std_tuple_const_char_ptr_>,
    ) {
        let allocator = allocator.const_cast();
        let other = other.as_pointer();
        std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_18_4(this.clone(), LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((other ).clone() ), <std___cpp2rust_indices_0_ >::default() ) ;
    }
}
impl std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {
    pub fn constructor_14_2(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
        other: RvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
    ) {
        let allocator = allocator.const_cast();
        let other = other.as_pointer();
        std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_18_5(this.clone(), LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((other ).clone() ), <std___cpp2rust_indices_0_ >::default() ) ;
    }
}
impl std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {
    fn constructor_18_4(
        this: Ptr<Self>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
        other: RvalueRef<std_tuple_const_char_ptr_>,
        mut _a2: std___cpp2rust_indices_0_,
    ) {
        let allocator = allocator.const_cast();
        let other = other.as_pointer();
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_4_2(field_ptr!(this, __elements), <std_allocator_arg_t >::default() , LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((( { __cpp2rust_element_15 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) } ) ).as_pointer() )) ;
    }
}
impl std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {
    fn constructor_18_5(
        this: Ptr<Self>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
        other: RvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
        mut _a2: std___cpp2rust_indices_0_,
    ) {
        let allocator = allocator.const_cast();
        let other = other.as_pointer();
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_4_3(field_ptr!(this, __elements), <std_allocator_arg_t >::default() , LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((( { __cpp2rust_element_18 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) } ) ).as_pointer() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { #[offset(0)] #[byte_size(40)] pub __elements : std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , }
impl std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_6(field_ptr!(this, __elements), LvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
    }
    fn __assign_28_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
        mut _a1: std___cpp2rust_indices_0_,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        assign!(
            *({ __cpp2rust_element_18(LvalueRef::bind(field_ptr!(this, __elements)),) })
                .as_pointer() =
                *({ __cpp2rust_element_24(LvalueRef::bind(field_ptr!(other, __elements)),) })
                    .const_cast()
        );
    }
    fn __assign_moved_29_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
        mut _a1: std___cpp2rust_indices_0_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        assign!(
            *({ __cpp2rust_element_18(LvalueRef::bind(field_ptr!(this, __elements)),) })
                .as_pointer() = RvalueRef(
                *({ __cpp2rust_element_18(LvalueRef::bind(field_ptr!(other, __elements)),) })
                    .as_pointer()
            )
        );
    }
}
impl CopyAssignable for std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) -> LvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > { let this = this.as_pointer(); let other = other.const_cast(); ( { std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::__assign_28_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) -> LvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > { let this = this.as_pointer(); let other = other.as_pointer(); ( { std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::__assign_moved_29_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_10_1(this: Ptr<Self>, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, ) { let allocator = allocator.const_cast(); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3_1(field_ptr!(this, __elements), tag , LvalueRef::bind((allocator ).clone() )) ;
} }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_12_2(this: Ptr<Self>, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, values_2: RvalueRef<i32 >, values_3: Ptr< i8 > , values_4: RvalueRef<std_tuple_const_char_ptr_ >, ) { let allocator = allocator.const_cast(); let values_2 = values_2.as_pointer(); let values_4 = values_4.as_pointer(); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_4_2(field_ptr!(this, __elements), tag , LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((values_2 ).clone() ), (values_3 ).clone() , RvalueRef::bind((values_4 ).clone() )) ;
} }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_14_3(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, other: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, ) { let allocator = allocator.const_cast(); let other = other.as_pointer(); std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_18_4(this.clone(), LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((other ).clone() ), <std___cpp2rust_indices_0__1__2_ >::default() ) ;
} }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ {  fn constructor_18_4(this: Ptr<Self>, allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_ >>, other: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, mut _a2: std___cpp2rust_indices_0__1__2_ , ) { let allocator = allocator.const_cast(); let other = other.as_pointer(); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_4_3(field_ptr!(this, __elements), <std_allocator_arg_t >::default() , LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((( { __cpp2rust_element_19 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) } ) ).as_pointer() ), RvalueRef::bind((( { __cpp2rust_element_16 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __elements) , __base) ) , ) } ) ).as_pointer() ), RvalueRef::bind((( { __cpp2rust_element_17 ( LvalueRef ::bind ( field_ptr!(field_ptr!(field_ptr!(other , __elements) , __base) , __base) ) , ) } ) ).as_pointer() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[byte_size(88)]
pub struct std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { #[offset(0)] #[byte_size(88)] pub __elements : std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_6(field_ptr!(this, __elements), LvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
} pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
} }
impl std_tuple_const_char_ptr_ {
    pub fn constructor_2_1(this: Ptr<Self>, values: LvalueRef<Const<Ptr<i8>>>) {
        let values = values.const_cast();
        std___cpp2rust_tuple_elements_0__const_char_ptr_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__const_char_ptr_,
}
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_12_1(this: Ptr<Self>, mut tag: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, values_2: RvalueRef<i32 >, values_3: Ptr< i8 > , ) { let allocator = allocator.const_cast(); let values_2 = values_2.as_pointer(); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_4_1(field_ptr!(this, __elements), tag , LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((values_2 ).clone() ), (values_3 ).clone() ) ;
} }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_14_2(this: Ptr<Self>, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, other: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let allocator = allocator.const_cast(); let other = other.as_pointer(); std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_18_3(this.clone(), LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((other ).clone() ), <std___cpp2rust_indices_0__1_ >::default() ) ;
} }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {  fn constructor_18_3(this: Ptr<Self>, allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, other: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, mut _a2: std___cpp2rust_indices_0__1_ , ) { let allocator = allocator.const_cast(); let other = other.as_pointer(); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_4_2(field_ptr!(this, __elements), <std_allocator_arg_t >::default() , LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((( { __cpp2rust_element_23 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) } ) ).as_pointer() ), RvalueRef::bind((( { __cpp2rust_element_20 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __elements) , __base) ) , ) } ) ).as_pointer() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[byte_size(48)]
pub struct std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { #[offset(0)] #[byte_size(48)] pub __elements : std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , }
impl std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_6(field_ptr!(this, __elements), LvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
} pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tuple_elements_0__int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
} }
pub fn get_25(
    t: LvalueRef<
        std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
) -> LvalueRef<Vec<i8>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_4(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_26(
    t: LvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
) -> LvalueRef<std_allocator_arg_t> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_5(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_27(
    t: LvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
) -> LvalueRef<Const<CxxAllocator<i32>>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_6(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn get_28(
    t: LvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_7(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_29(t: LvalueRef<std_tuple_int_refref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_11(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_30(
    t: LvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_16(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_31(
    t: LvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) -> LvalueRef<
    std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___,
> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_17(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_32(
    t: LvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_18(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_33(
    t: LvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_19(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_34(
    t: LvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,
) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_20(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_35(t: LvalueRef<std_tuple_int_refref__char_refref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_21(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_36(t: LvalueRef<std_tuple_int_refref__char_refref_>) -> LvalueRef<i8> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_22(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_37(
    t: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
) -> LvalueRef<
    Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({ __cpp2rust_element_24(LvalueRef::bind(field_ptr!(t, __elements))) }).const_cast(),
    );
}
pub fn get_38(
    t: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
) -> RvalueRef<std_allocator_arg_t> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({ __cpp2rust_element_5(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_39(
    t: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
) -> LvalueRef<Const<CxxAllocator<i32>>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_6(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn get_40(
    t: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
) -> RvalueRef<i32> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({
            __cpp2rust_element_7(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_41(
    t: RvalueRef<std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >,
) -> RvalueRef<std_piecewise_construct_t> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({ __cpp2rust_element_8(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_42(
    t: RvalueRef<std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >,
) -> RvalueRef<std_tuple_int_refref_> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({
            __cpp2rust_element_9(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_43(
    t: RvalueRef<std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >,
) -> RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({
            __cpp2rust_element_10(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_44(
    t: RvalueRef<std_tuple_int_refref__int_refref__const_std_allocator_int__ref_>,
) -> RvalueRef<i32> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({ __cpp2rust_element_12(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_45(
    t: RvalueRef<std_tuple_int_refref__int_refref__const_std_allocator_int__ref_>,
) -> RvalueRef<i32> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({
            __cpp2rust_element_13(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_46(
    t: RvalueRef<std_tuple_int_refref__int_refref__const_std_allocator_int__ref_>,
) -> LvalueRef<Const<CxxAllocator<i32>>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_14(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .const_cast(),
    );
}pub fn make_tuple_47 ( values_0: LvalueRef<Const<std_piecewise_construct_t >>, values_1: RvalueRef<std_tuple_int_refref_ >, values_2: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ >, ) -> std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__{
    let values_0 = values_0.const_cast();
    let values_1 = values_1.as_pointer();
    let values_2 = values_2.as_pointer();
    return {
        let __v: Value<std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::constructor_3_1(__v.as_pointer(), LvalueRef::bind((values_0 ).clone() ), RvalueRef::bind((values_1 ).clone() ), RvalueRef::bind((values_2 ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn make_tuple_48(values: Ptr<i8>) -> std_tuple_const_char_ptr_ {
    return {
        temporary!(__tmp_2: Value<Ptr< i8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_tuple_const_char_ptr_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_tuple_const_char_ptr_::constructor_2_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_2 = Rc::new(RefCell::new((values).clone()))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn forward_as_tuple_49(values: RvalueRef<i32>) -> std_tuple_int_refref_ {
    let values = values.as_pointer();
    return {
        let __v: Value<std_tuple_int_refref_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int_refref_::constructor_3_1(__v.as_pointer(), RvalueRef::bind((values).clone()));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn forward_as_tuple_50(
    values_0: RvalueRef<i32>,
    values_1: RvalueRef<i8>,
) -> std_tuple_int_refref__char_refref_ {
    let values_0 = values_0.as_pointer();
    let values_1 = values_1.as_pointer();
    return {
        let __v: Value<std_tuple_int_refref__char_refref_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int_refref__char_refref_::constructor_3_1(
            __v.as_pointer(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn __cpp2rust_apply_51(
    f: RvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
    mut _a2: std___cpp2rust_indices_0__1__2_,
) -> Ptr<T> {
    let f = f.as_pointer();
    let t = t.as_pointer();
    return ({
        __invoke_1(
            RvalueRef::bind((f).clone()),
            RvalueRef::bind(({ get_38(RvalueRef::bind((t).clone())) }).as_pointer()),
            LvalueRef::bind(({ get_39(RvalueRef::bind((t).clone())) }).const_cast()),
            RvalueRef::bind(({ get_40(RvalueRef::bind((t).clone())) }).as_pointer()),
        )
    });
}
pub fn apply_52(
    f: RvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
) -> Ptr<T> {
    let f = f.as_pointer();
    let t = t.as_pointer();
    return ({
        __cpp2rust_apply_51(
            RvalueRef::bind((f).clone()),
            RvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1__2_>::default(),
        )
    });
}
pub fn __cpp2rust_make_from_tuple_53(
    t: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
    mut _a1: std___cpp2rust_indices_0__1__2_,
) -> T {
    let t = t.as_pointer();
    return {
        let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        T::constructor_1(
            __v.as_pointer(),
            {
                (*({ get_38(RvalueRef::bind((t).clone())) })
                    .as_pointer()
                    .upgrade()
                    .deref())
            },
            LvalueRef::bind(({ get_39(RvalueRef::bind((t).clone())) }).const_cast()),
            (({ get_40(RvalueRef::bind((t).clone())) })
                .as_pointer()
                .read()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn __cpp2rust_make_from_tuple_54(
    __return: Ptr<(Value<i32>, Value<T>)>,
    t: RvalueRef<std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >,
    mut _a1: std___cpp2rust_indices_0__1__2_,
) {
    let t = t.as_pointer();
    ({
        pair_construct_55(
            __return.clone(),
            {
                (*({ get_41(RvalueRef::bind((t).clone())) })
                    .as_pointer()
                    .upgrade()
                    .deref())
            },
            {
                let __v: Value<std_tuple_int_refref_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_tuple_int_refref_::constructor_5(
                    __v.as_pointer(),
                    RvalueRef::bind(({ get_42(RvalueRef::bind((t).clone())) }).as_pointer()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<
                    std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_,
                > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_::constructor_5(__v.as_pointer(), RvalueRef::bind((( { get_43 ( RvalueRef ::bind ( (t ).clone() ) , ) } ) ).as_pointer() )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        )
    });
    return;
}
pub fn __cpp2rust_make_from_tuple_56(
    __return: Ptr<CxxVector<i32>>,
    t: RvalueRef<std_tuple_int_refref__int_refref__const_std_allocator_int__ref_>,
    mut _a1: std___cpp2rust_indices_0__1__2_,
) {
    let t = t.as_pointer();
    CxxVector::construct(
        (__return.clone()),
        (
            ((({ get_44(RvalueRef::bind((t).clone())) })
                .as_pointer()
                .read()) as usize),
            (({ get_45(RvalueRef::bind((t).clone())) })
                .as_pointer()
                .read()),
        ),
    );
    return;
}
pub fn make_from_tuple_57(
    t: RvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
) -> T {
    let t = t.as_pointer();
    return ({
        __cpp2rust_make_from_tuple_53(
            RvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1__2_>::default(),
        )
    });
}
pub fn make_from_tuple_58(
    __return: Ptr<(Value<i32>, Value<T>)>,
    t: RvalueRef<std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ >,
) {
    let t = t.as_pointer();
    ({
        __cpp2rust_make_from_tuple_54(
            __return.clone(),
            RvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1__2_>::default(),
        )
    });
    return;
}
pub fn make_from_tuple_59(
    __return: Ptr<CxxVector<i32>>,
    t: RvalueRef<std_tuple_int_refref__int_refref__const_std_allocator_int__ref_>,
) {
    let t = t.as_pointer();
    ({
        __cpp2rust_make_from_tuple_56(
            __return.clone(),
            RvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1__2_>::default(),
        )
    });
    return;
}
pub fn __cpp2rust_element_order_60(
    a: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ operator_cmp_61(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_order_62(
    a: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
    b: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
            ({
                __cpp2rust_element_order_60(
                    LvalueRef::bind(({ get_37(LvalueRef::bind((a).clone())) }).const_cast()),
                    LvalueRef::bind(({ get_37(LvalueRef::bind((b).clone())) }).const_cast()),
                )
            }),
        ));
        if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
            return (*order.borrow());
        }
        return ({
            __cpp2rust_tuple_order_63(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_order_63(
    a: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
    b: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn operator_cmp_64(
    a: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
    b: LvalueRef<Const<std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        __cpp2rust_tuple_order_62(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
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
pub struct std___cpp2rust_using_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{}
impl std___cpp2rust_using_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub fn make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int_const_char__ref_arr2arr ( __return: Ptr< std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args_1: RvalueRef<i32 >, args_2 : Ptr< i8 > , ) { let allocator = allocator.const_cast(); let args_1 = args_1.as_pointer(); { { std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_12_1(__return.clone(), allocator_arg_2 .with(|rc| *rc.borrow()) , LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((args_1 ).clone() ), (args_2 ).clone() ) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub fn make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( __return: Ptr< std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let allocator = allocator.const_cast(); let args = args.as_pointer(); { { std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_14_2(__return.clone(), allocator_arg_2 .with(|rc| *rc.borrow()) , LvalueRef::bind((allocator ).clone() ), RvalueRef::bind((args ).clone() )) ;
return ;
;
} } panic!("ub: non-void function does not return a value") } }pub fn __cpp2rust_new_node_65 ( allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)> >>, args_1: LvalueRef<Const<std_piecewise_construct_t >>, args_2: RvalueRef<std_tuple_int_refref_ >, args_3: RvalueRef<std_tuple_int_refref__char_refref_ >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_1(__p.clone(), LvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() ), RvalueRef::bind((args_3 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_66 ( allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2_2(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_67 ( allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)> >>, args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_3(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_68 ( allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)> >>, args: RvalueRef<(Value<i32>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_4(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_69(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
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
pub fn __cpp2rust_copied_70(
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
}
pub fn __cpp2rust_copied_71(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_72(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ operator_eq_73(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_74(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_75(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({
            __cpp2rust_same_allocator_72(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_76(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_77(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    other: LvalueRef<std_pmr_polymorphic_allocator_char_>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_78(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_79(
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
pub fn __cpp2rust_copy_allocator_80(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    other: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_81(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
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
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) && (i < other.size_) {
                'for_body: {
                    if ({
                        char_traits_lt_83(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    }) {
                        return -1_i32;
                    }
                    if ({
                        char_traits_lt_83(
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
pub fn operator_cmp_84(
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
pub fn operator_shl_85(
    out: LvalueRef<Stream>,
    chars: std_basic_string_view_char__std_char_traits_char__,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let chars: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(chars));
    return LvalueRef::bind({
        let mut __tmp_3 = {
            {
                let mut __tmp_4 = {
                    ({
                        std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                            chars.as_pointer(),
                        ))
                    })
                };
                let mut __tmp_5 = {
                    ({
                        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                            chars.as_pointer(),
                        ))
                    })
                };
                let mut __v = Vec::with_capacity((__tmp_5) + 1);
                (__tmp_4).with_slice((__tmp_5), |__s| __v.extend_from_slice(__s));
                __v.push(0);
                __v
            }
        };
        out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_3))));
        (out).clone()
    });
}
libcc2rs::shared_static!(
    pub static npos_86: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
pub fn operator_cmp_61(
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
        operator_cmp_84(
            ({
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind((a ).clone()) , )
            }),
            ({
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind((b ).clone()) , )
            }),
        )
    });
}
pub fn operator_shl_87(
    os: LvalueRef<Stream>,
    s: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    let s = s.const_cast();
    return LvalueRef ::bind ( (( { operator_shl_85 ( LvalueRef ::bind ( (os ).clone() ) , ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind((s ).clone()) , ) } ) , ) } ) ).as_pointer() ) ;
}
pub type anon_88 = usize;
pub const anon_88___local: anon_88 = 15;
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
            temporary!(__tmp_6: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(this.clone(), LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(( { __cpp2rust_copied_70 ( LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ))) ))
        };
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
        ({
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn to_std_basic_string_view_char__std_char_traits_char__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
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
        return if (this.with(|__s| __s.capacity_) > (anon_88___local as usize)) {
            this.with(|__s| __s.capacity_)
        } else {
            (anon_88___local as usize)
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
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
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            if ({
                __cpp2rust_takes_memory_75(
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
                    __cpp2rust_move_allocator_77(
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
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_7: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_7 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_89(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_7.as_pointer()),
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
            std::process::abort();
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
                allocator_traits_allocate_90(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    (n).wrapping_add(1_usize),
                )
            });
            {
                let mut i: usize = 0_usize;
                'loop_: while (i <= n) {
                    'for_body: {
                        ({
                            allocator_traits_construct_91(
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
                    allocator_traits_deallocate_92(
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
            __cpp2rust_same_allocator_72(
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
            std::process::abort();
        }
        return if ( ( n < ( 2_usize ) . wrapping_mul ( ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) ) ) && ( ( n > ( anon_88___local as usize ) ) ) { ( 2_usize ) . wrapping_mul ( ( { std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) } else { n } ;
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
                __cpp2rust_replaces_allocator_79(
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
                __cpp2rust_copy_allocator_80(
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
    pub static memory_order_seq_cst_93: Value<std_memory_order> =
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
pub fn operator_eq_95(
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
pub fn new_delete_resource_96() -> Ptr<std_pmr_memory_resource> {
    let _ = resource_97.with(|_| ());
    return (*resource_97.with(Value::clone).borrow()).clone();
}
pub fn __cpp2rust_default_resource_98() -> LvalueRef<std_atomic_std_pmr_memory_resource_ptr_> {
    let _ = resource_99.with(|_| ());
    return LvalueRef::bind(resource_99.with(|v| v.as_pointer()));
}
pub fn get_default_resource_100() -> Ptr<std_pmr_memory_resource> {
    return ({
        std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::load ( LvalueRef::bind(field_ptr!(field_ptr!((( { __cpp2rust_default_resource_98 ( ) } ) ).as_pointer() , __base) , __base) ) , memory_order_seq_cst_93 .with(|rc| *rc.borrow()) , )
    });
}
impl std_pmr_polymorphic_allocator_char_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
    ) {
        let other = other.const_cast();
        field!(this, resource_).write(( { std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::resource ( LvalueRef::bind((other ).clone()) , ) } ) );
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
}
impl Default for std_pmr_polymorphic_allocator_char_ {
    fn default() -> Self {
        {
            std_pmr_polymorphic_allocator_char_ {
                resource_: ({ get_default_resource_100() }),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    resource_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut resource: Ptr< std_pmr_memory_resource > , ) { field!(this, resource_).write((resource ).clone() ); } pub fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> Ptr< std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > { let this = this.as_pointer(); if ( count > ( ( ( ( ( ( - 1_i32 as usize ) as usize ) ) . wrapping_div ( 2_usize ) as u64 ) ) . wrapping_div ( ( 48usize as u64 ) ) as usize ) ) { ::libcc2rs::throw({ let __p = Ptr::alloc(<std_bad_array_new_length  as ZeroInitialization>::zero_init()); std_bad_array_new_length::constructor_1(__p.clone()) ;
__p } , "bad_array_new_length", [("St20bad_array_new_length", |__p| Box::new(__p)), ("St9bad_alloc", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))), ("St9exception", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))), ]) ;
} return ( { std_pmr_memory_resource::allocate ( LvalueRef::bind(this .with(|__s| __s . resource_ .clone()) ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( 48usize as u64 ) ) as usize ) , 8usize , ) } ) .reinterpret_cast::<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>() ;
} pub fn deallocate ( this: LvalueRef<Self> , mut memory : Ptr< std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , mut count : usize , ) { let this = this.as_pointer(); ( { std_pmr_memory_resource::deallocate ( LvalueRef::bind(this .with(|__s| __s . resource_ .clone()) ) , (memory ).to_any() , ( ( ( count as u64 ) ) . wrapping_mul ( ( 48usize as u64 ) ) as usize ) , 8usize , ) } ) ;
} pub fn select_on_container_copy_construction ( this: LvalueRef<Const<Self>> , ) -> std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { let this = this.const_cast(); return <std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >::default() ;
} pub fn resource ( this: LvalueRef<Const<Self>> , ) -> Ptr< std_pmr_memory_resource > { let this = this.const_cast(); return this .with(|__s| __s . resource_ .clone()) ;
} pub fn construct_14_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______int_const_char__ref_arr2arr ( this: LvalueRef<Self> , mut object : Ptr< std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , args_1: RvalueRef<i32 >, args_2 : Ptr< i8 > , ) { let this = this.as_pointer(); let args_1 = args_1.as_pointer(); { let __p = ((object ).to_any() ).reinterpret_cast::<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >(); ( { std___cpp2rust_using_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int_const_char__ref_arr2arr ( __p.clone() , LvalueRef ::bind ( (this ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , (args_2 ).clone() , ) } ) ;
__p } ;
} pub fn construct_14_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( this: LvalueRef<Self> , mut object : Ptr< std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , args: RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let this = this.as_pointer(); let args = args.as_pointer(); { let __p = ((object ).to_any() ).reinterpret_cast::<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >(); ( { std___cpp2rust_using_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_1_class_std_pmr_polymorphic_allocator_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( __p.clone() , LvalueRef ::bind ( (this ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
__p } ;
} pub fn destroy_15_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( this: LvalueRef<Self> , mut object : Ptr< std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , ) { let this = this.as_pointer(); Destructible::destroy(ReferenceBinding::bind_lvalue((object ).clone())) ;
} }
impl Default for std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn default() -> Self { { std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { resource_ : ( { get_default_resource_100 ( ) } ) , } } } }
pub fn operator_eq_73(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        operator_eq_95(
            LvalueRef::bind(
                ({ std_pmr_polymorphic_allocator_char_::resource(LvalueRef::bind((a).clone())) }),
            ),
            LvalueRef::bind(
                ({ std_pmr_polymorphic_allocator_char_::resource(LvalueRef::bind((b).clone())) }),
            ),
        )
    });
}
libcc2rs::shared_static!(
    static resource_97: Value<Ptr<std_pmr_memory_resource>> = Rc::new(RefCell::new(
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
libcc2rs::shared_static!(
    static resource_99: Value<std_atomic_std_pmr_memory_resource_ptr_> = {
        let __v: Value<std_atomic_std_pmr_memory_resource_ptr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_atomic_std_pmr_memory_resource_ptr_::constructor_2(
            __v.as_pointer(),
            ({ new_delete_resource_96() }),
        );
        __v
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{}
impl std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub fn key ( value: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>, ) -> LvalueRef<Const<i32 >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<i32>, Value<Vec<i8>>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<Vec<i8>>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_69 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1_1(this: Ptr<Self>, args_0: LvalueRef<Const<std_piecewise_construct_t >>, args_1: RvalueRef<std_tuple_int_refref_ >, args_2: RvalueRef<std_tuple_int_refref__char_refref_ >, ) { let args_0 = args_0.const_cast(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); ( { pair_construct_101 ( field_ptr!(this, value) , { (*args_0.upgrade().deref())  } , { let __v: Value<std_tuple_int_refref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_tuple_int_refref_::constructor_5(__v.as_pointer(), RvalueRef::bind((args_1 ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std_tuple_int_refref__char_refref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_tuple_int_refref__char_refref_::constructor_5(__v.as_pointer(), RvalueRef::bind((args_2 ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1_4(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<Vec<i8>>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_2_2(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<i32 >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()) ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(vec![0] ) ;
} ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<i32>, Value<Vec<i8>>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ {  fn upcast(__p: Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > ) -> Ptr< std___cpp2rust_tree_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____> for std___cpp2rust_tree_link {  fn downcast(__p: Ptr< std___cpp2rust_tree_link > ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
} }
pub fn __cpp2rust_tree_next_102(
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
pub fn __cpp2rust_tree_previous_103(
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
pub fn __cpp2rust_tree_replace_104(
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
pub fn __cpp2rust_tree_rotate_left_105(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_104((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_106(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_104((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_107(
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
                ({ __cpp2rust_tree_rotate_left_105((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_106((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_106((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_105((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<i32>, Value<Vec<i8>>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<i32>, Value<Vec<i8>>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > { let this = this.as_pointer(); let __rhs = ( { __cpp2rust_tree_next_102 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
let __rhs = ( { __cpp2rust_tree_next_102 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<i32>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<i32>, Value<Vec<i8>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<i32>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_eq_108(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<Vec<i8>>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_71 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_69 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_74 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_8: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_8 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_108 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_8.as_pointer() ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_9: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_75_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_103 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_107 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_10: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_10, ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_10.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_75_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn emplace_44_const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple_int_refref__char_refref_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > , args_0: LvalueRef<Const<std_piecewise_construct_t >>, args_1: RvalueRef<std_tuple_int_refref_ >, args_2: RvalueRef<std_tuple_int_refref__char_refref_ >, ) { let this = this.as_pointer(); let args_0 = args_0.const_cast(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__insert_node ( LvalueRef::bind(this.clone()) , __return.clone() , ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_75_const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple_int_refref__char_refref_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) , ) } ) ;
return ;
;
} fn __new_75_const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple_int_refref__char_refref_ ( this: LvalueRef<Const<Self>> , args_0: LvalueRef<Const<std_piecewise_construct_t >>, args_1: RvalueRef<std_tuple_int_refref_ >, args_2: RvalueRef<std_tuple_int_refref__char_refref_ >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.const_cast(); let args_0 = args_0.const_cast(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_65 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_66 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_67 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_68 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_81 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_76 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_78 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__std_basic_string_char___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__std_basic_string_char___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_> for std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ {  fn upcast(__p: Ptr< std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____> for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ > ) -> Ptr< std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____>(offset_of_field!(std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____, __base))) } }
impl std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_12: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_11: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(((*((*temporary!(__tmp_12, ( { std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_12.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > , key: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::__try_emplace_12_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > , key: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_13: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_13 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_13.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
pub fn uses_allocator_construction_args_109(
    a_: LvalueRef<Const<CxxAllocator<i32>>>,
    args_: RvalueRef<i32>,
) -> std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ {
    let a_ = a_.const_cast();
    let args_ = args_.as_pointer();
    {
        {
            return {
                let __v: Value<
                    std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_,
                > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(allocator_arg_2.with(|v| v.as_pointer()) ), LvalueRef::bind((a_ ).clone() ), RvalueRef::bind((args_ ).clone() )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn uses_allocator_construction_args_110(
    a_: LvalueRef<Const<CxxAllocator<i32>>>,
    args_: RvalueRef<i32>,
) -> std_tuple_int_refref_ {
    let a_ = a_.const_cast();
    let args_ = args_.as_pointer();
    {
        const _: () = assert!(true, "is_constructible_v<_Tp, _Args...>");;
        return {
            let __v: Value<std_tuple_int_refref_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_tuple_int_refref_::constructor_3_1(
                __v.as_pointer(),
                RvalueRef::bind((args_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn uses_allocator_construction_args_111(
    a_: LvalueRef<Const<CxxAllocator<i32>>>,
    args__1: RvalueRef<i32>,
    args__2: RvalueRef<i32>,
) -> std_tuple_int_refref__int_refref__const_std_allocator_int__ref_ {
    let a_ = a_.const_cast();
    let args__1 = args__1.as_pointer();
    let args__2 = args__2.as_pointer();
    {
        {
            const _: () = assert!(true, "is_constructible_v<_Tp, _Args..., const _Alloc&>");;
            return {
                let __v: Value<std_tuple_int_refref__int_refref__const_std_allocator_int__ref_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_tuple_int_refref__int_refref__const_std_allocator_int__ref_::constructor_3_1(
                    __v.as_pointer(),
                    RvalueRef::bind((args__1).clone()),
                    RvalueRef::bind((args__2).clone()),
                    LvalueRef::bind((a_).clone()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}pub fn uses_allocator_construction_args_112 ( a_: LvalueRef<Const<CxxAllocator<i32> >>, u_: RvalueRef<i32 >, v_: RvalueRef<i32 >, ) -> std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__{
    let a_ = a_.const_cast();
    let u_ = u_.as_pointer();
    let v_ = v_.as_pointer();
    return {
        temporary!(__tmp_14: Value<std_tuple_int_refref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_14 = Rc::new(RefCell::new(
                    ({
                        uses_allocator_construction_args_110(
                            LvalueRef::bind((a_).clone()),
                            RvalueRef::bind((u_).clone()),
                        )
                    })
                ))
            );
            temporary!(
                __tmp_15 = Rc::new(RefCell::new(
                    ({
                        uses_allocator_construction_args_109(
                            LvalueRef::bind((a_).clone()),
                            RvalueRef::bind((v_).clone()),
                        )
                    })
                ))
            );
            make_tuple_47(
                LvalueRef::bind(piecewise_construct_0.with(|v| v.as_pointer())),
                RvalueRef::bind(__tmp_14.as_pointer()),
                RvalueRef::bind(__tmp_15.as_pointer()),
            )
        })
    };
}
pub fn make_obj_using_allocator_113(
    a_: LvalueRef<Const<CxxAllocator<i32>>>,
    args_: RvalueRef<i32>,
) -> T {
    let a_ = a_.const_cast();
    let args_ = args_.as_pointer();
    return {
        temporary!(__tmp_16: Value<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_16 = Rc::new(RefCell::new(
                    ({
                        uses_allocator_construction_args_109(
                            LvalueRef::bind((a_).clone()),
                            RvalueRef::bind((args_).clone()),
                        )
                    })
                ))
            );
            make_from_tuple_57(RvalueRef::bind(__tmp_16.as_pointer()))
        })
    };
}
pub fn make_obj_using_allocator_114(
    __return: Ptr<(Value<i32>, Value<T>)>,
    a_: LvalueRef<Const<CxxAllocator<i32>>>,
    args__1: RvalueRef<i32>,
    args__2: RvalueRef<i32>,
) {
    let a_ = a_.const_cast();
    let args__1 = args__1.as_pointer();
    let args__2 = args__2.as_pointer();
    {
        temporary!(__tmp_17: Value<std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_17 = Rc::new(RefCell::new(
                    ({
                        uses_allocator_construction_args_112(
                            LvalueRef::bind((a_).clone()),
                            RvalueRef::bind((args__1).clone()),
                            RvalueRef::bind((args__2).clone()),
                        )
                    })
                ))
            );
            make_from_tuple_58(__return.clone(), RvalueRef::bind(__tmp_17.as_pointer()))
        })
    };
    return;
}
pub fn make_obj_using_allocator_115(
    __return: Ptr<CxxVector<i32>>,
    a_: LvalueRef<Const<CxxAllocator<i32>>>,
    args__1: RvalueRef<i32>,
    args__2: RvalueRef<i32>,
) {
    let a_ = a_.const_cast();
    let args__1 = args__1.as_pointer();
    let args__2 = args__2.as_pointer();
    {
        temporary!(__tmp_18: Value<std_tuple_int_refref__int_refref__const_std_allocator_int__ref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_18 = Rc::new(RefCell::new(
                    ({
                        uses_allocator_construction_args_111(
                            LvalueRef::bind((a_).clone()),
                            RvalueRef::bind((args__1).clone()),
                            RvalueRef::bind((args__2).clone()),
                        )
                    })
                ))
            );
            make_from_tuple_59(__return.clone(), RvalueRef::bind(__tmp_18.as_pointer()))
        })
    };
    return;
}
pub fn uninitialized_construct_using_allocator_116(
    p_: Ptr<T>,
    a_: LvalueRef<Const<CxxAllocator<i32>>>,
    args_: RvalueRef<i32>,
) -> Ptr<T> {
    let a_ = a_.const_cast();
    let args_ = args_.as_pointer();
    let p_: Value<Ptr<T>> = Rc::new(RefCell::new(p_));
    return {
        temporary!(__tmp_19: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_19 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {
                        let p_: Ptr<Ptr<T>> = p_.as_pointer();
                    },
                    |xs__0: RvalueRef<std_allocator_arg_t>,
                     xs__1: LvalueRef<Const<CxxAllocator<i32>>>,
                     xs__2: RvalueRef<i32>|
                     -> Ptr<T> {
                        let xs__0 = xs__0.as_pointer();
                        let xs__1 = xs__1.const_cast();
                        let xs__2 = xs__2.as_pointer();
                        return ({
                            construct_at_117(
                                (p_.read()),
                                RvalueRef::bind((xs__0).clone()),
                                LvalueRef::bind((xs__1).clone()),
                                RvalueRef::bind((xs__2).clone()),
                            )
                        });
                    }
                )))
            );
            temporary!(
                __tmp_20 = Rc::new(RefCell::new(
                    ({
                        uses_allocator_construction_args_109(
                            LvalueRef::bind((a_).clone()),
                            RvalueRef::bind((args_).clone()),
                        )
                    })
                ))
            );
            apply_52(
                RvalueRef::bind(__tmp_19.as_pointer()),
                RvalueRef::bind(__tmp_20.as_pointer()),
            )
        })
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub k: i32,
}
impl T {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut _a0: std_allocator_arg_t,
        _a1: LvalueRef<Const<CxxAllocator<i32>>>,
        mut x: i32,
    ) {
        let _a1 = _a1.const_cast();
        field!(this, k).write(x);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ more_118() });
    let a: Value<CxxAllocator<i32>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
    let _dtor_a = DestroyGuard::new(&a);
    object!(
        t,
        T::constructor_1(
            allocator_arg_2.with(|rc| *rc.borrow()),
            LvalueRef::bind(a.as_pointer()),
            3
        )
    );
    {
        {
            let mut __tmp_21 = { { (*t.borrow()).k } };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_21)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(
        q,
        (std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___),
        |q| {
            temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_12_1(q.clone(), allocator_arg_2 .with(|rc| *rc.borrow()) , LvalueRef::bind(a .as_pointer() ), RvalueRef::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(1 ))) ), Ptr::<i8 >::from_string_literal(b"x" ) )
        }
    );
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_str(&string_bytes(
                    (&(*({ get_25(LvalueRef::bind(q.as_pointer())) })
                        .as_pointer()
                        .upgrade()
                        .deref())),
                ))
            });
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(m, std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1());
    {
        temporary!(__tmp_24: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<std_tuple_int_refref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<std_tuple_int_refref__char_refref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_23 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_24 = Rc::new(RefCell::new(1)));
                            forward_as_tuple_49(RvalueRef::bind(__tmp_24.as_pointer()))
                        })
                    ))
                );
                temporary!(
                    __tmp_25 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_26 = Rc::new(RefCell::new(3)));
                            temporary!(__tmp_27 = Rc::new(RefCell::new(('z' as i8))));
                            forward_as_tuple_50(
                                RvalueRef::bind(__tmp_26.as_pointer()),
                                RvalueRef::bind(__tmp_27.as_pointer()),
                            )
                        })
                    ))
                );
                std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::emplace_44_const_struct_std_piecewise_construct_t_ref_class_std_tuple_int_refref__class_std_tuple_int_refref__char_refref_ ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __v.as_pointer() , LvalueRef ::bind ( piecewise_construct_0.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_23.as_pointer() ) , RvalueRef ::bind ( __tmp_25.as_pointer() ) , )
            });
        }
    };
    {
        temporary!(__tmp_29: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_28 = {
                    ((*(( { temporary!(__tmp_29 = Rc::new(RefCell::new(1 ))); std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_29.as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ).clone()
                };
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_28))));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    let mut p: Ptr<i32> = Ptr::alloc(4);
    {
        {
            let mut __tmp_30 = { (p.read()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_30)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    p.delete();
    let mut v: AnyPtr = libcc2rs::c_malloc((16_usize));
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((!((v).is_null()))));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    libcc2rs::c_free(((v).clone()));
    let mut u: T = {
        temporary!(__tmp_31: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_31 = Rc::new(RefCell::new(9)));
            make_obj_using_allocator_113(
                LvalueRef::bind(a.as_pointer()),
                RvalueRef::bind(__tmp_31.as_pointer()),
            )
        })
    };
    {
        {
            let mut __tmp_32 = { u.k };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_32)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(w, ((Value<i32>, Value<T>)), |w| {
        temporary!(__tmp_33: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_33 = Rc::new(RefCell::new(5)));
            temporary!(__tmp_34 = Rc::new(RefCell::new(6)));
            make_obj_using_allocator_114(
                w.clone(),
                LvalueRef::bind(a.as_pointer()),
                RvalueRef::bind(__tmp_33.as_pointer()),
                RvalueRef::bind(__tmp_34.as_pointer()),
            )
        })
    });
    {
        {
            {
                let mut __tmp_35 = { (*(*w.borrow()).0.borrow()) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_35)));
            };
            {
                let mut __tmp_36 = { { (*(*w.borrow()).1.borrow()).k } };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_36)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(z, (CxxVector<i32>), |z| {
        temporary!(__tmp_37: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_37 = Rc::new(RefCell::new(3)));
            temporary!(__tmp_38 = Rc::new(RefCell::new(4)));
            make_obj_using_allocator_115(
                z.clone(),
                LvalueRef::bind(a.as_pointer()),
                RvalueRef::bind(__tmp_37.as_pointer()),
                RvalueRef::bind(__tmp_38.as_pointer()),
            )
        })
    });
    {
        match (
            {
                let mut __tmp_40 = { (((*z.borrow()).size()) as u64) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_40)));
                libcc2rs::cout()
            },
            { (({ (*z.borrow()).element((2_usize)) }).read()) },
        ) {
            (__tmp_39, mut __tmp_41) => {
                __tmp_39.with_mut(|__v: &mut Stream| __v.put((__tmp_41)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(s, S_119::constructor_1());
    let mut r: Ptr<T> = {
        temporary!(__tmp_42: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_42 = Rc::new(RefCell::new(8)));
            uninitialized_construct_using_allocator_116(
                S_119::b(s.as_pointer()).reinterpret_cast::<T>(),
                LvalueRef::bind(a.as_pointer()),
                RvalueRef::bind(__tmp_42.as_pointer()),
            )
        })
    };
    {
        {
            let mut __tmp_43 = { r.with(|__s| __s.k) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_43)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct S_119 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl S_119 {
    pub fn b(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
}
impl S_119 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<S_119 as ZeroInitialization>::zero_init());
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
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut initial_size: usize,
        mut upstream: Ptr<std_pmr_memory_resource>,
    ) {
        std_pmr_memory_resource::constructor_1(field_ptr!(this, __base));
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
            ({ get_default_resource_100() }),
        );
    }
    pub fn constructor_5(this: Ptr<Self>, mut initial_size: usize) {
        std_pmr_monotonic_buffer_resource::constructor_2(
            this.clone(),
            initial_size,
            ({ get_default_resource_100() }),
        );
    }
    pub fn constructor_6(this: Ptr<Self>, mut buffer: AnyPtr, mut size: usize) {
        std_pmr_monotonic_buffer_resource::constructor_3(
            this.clone(),
            (buffer).clone(),
            size,
            ({ get_default_resource_100() }),
        );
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
pub fn more_118() {
    object!(r, std_pmr_monotonic_buffer_resource::constructor_4());
    object!(
        a,
        std_pmr_polymorphic_allocator_char_::constructor_2((field_ptr!(r.as_pointer(), __base)))
    );
    object!(t, (std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ), |t| { temporary!(__tmp_44: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_45: Value<std_tuple_const_char_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_12_2(t.clone(), allocator_arg_2 .with(|rc| *rc.borrow()) , LvalueRef::bind(a .as_pointer() ), RvalueRef::bind(temporary!(__tmp_44 = Rc::new(RefCell::new(1 ))) ), Ptr::<i8 >::from_string_literal(b"two" ) , RvalueRef::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(( { make_tuple_48 ( Ptr::<i8 >::from_string_literal(b"three" ) , ) } ) ))) ))  });
    {
        temporary!(__tmp_50: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            match (
                match (
                    ({
                        operator_shl_87(
                            LvalueRef::bind(libcc2rs::cout()),
                            LvalueRef::bind(
                                ({ get_30(LvalueRef::bind(t.as_pointer())) }).as_pointer(),
                            ),
                        )
                    })
                    .as_pointer(),
                    {
                        ({
                            temporary!(
                                __tmp_50 = Rc::new(RefCell::new(
                                    ({
                                        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind((( { get_30 ( LvalueRef ::bind ( t .as_pointer() ) , ) } ) ).as_pointer() ) , )
                                    })
                                ))
                            );
                            operator_eq_73(
                                LvalueRef::bind(__tmp_50.as_pointer()),
                                LvalueRef::bind(a.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_48, mut __tmp_49) => {
                        __tmp_48.with_mut(|__v: &mut Stream| __v.put((__tmp_49)));
                        (__tmp_48).clone()
                    }
                },
                {
                    ({
                        temporary!(
                            __tmp_52 = Rc::new(RefCell::new(
                                ({
                                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind((( { get_32 ( LvalueRef ::bind ( (( { get_31 ( LvalueRef ::bind ( t .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) ).as_pointer() ) , )
                                })
                            ))
                        );
                        operator_eq_73(
                            LvalueRef::bind(__tmp_52.as_pointer()),
                            LvalueRef::bind(a.as_pointer()),
                        )
                    })
                },
            ) {
                (__tmp_47, mut __tmp_51) => {
                    __tmp_47.with_mut(|__v: &mut Stream| __v.put((__tmp_51)));
                    (__tmp_47).clone()
                }
            },
        ) {
            (__tmp_46,) => {
                __tmp_46.with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    object!(u, std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_14_3(allocator_arg_2 .with(|rc| *rc.borrow()) , LvalueRef::bind(a .as_pointer() ), RvalueRef::bind(t .as_pointer() )));
    object!(v, std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_10_1(allocator_arg_2 .with(|rc| *rc.borrow()) , LvalueRef::bind(a .as_pointer() )));
    match (
        match (
            match (
                ({
                    operator_shl_87(
                        LvalueRef::bind(libcc2rs::cout()),
                        LvalueRef::bind(({ get_30(LvalueRef::bind(u.as_pointer())) }).as_pointer()),
                    )
                })
                .as_pointer(),
                {
                    (({ get_33(LvalueRef::bind(v.as_pointer())) })
                        .as_pointer()
                        .read())
                },
            ) {
                (__tmp_55, mut __tmp_56) => {
                    __tmp_55.with_mut(|__v: &mut Stream| __v.put((__tmp_56)));
                    (__tmp_55).clone()
                }
            },
            {
                (({
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::size ( LvalueRef::bind((( { get_30 ( LvalueRef ::bind ( v .as_pointer() ) , ) } ) ).as_pointer() ) , )
                }) as u64)
            },
        ) {
            (__tmp_54, mut __tmp_57) => {
                __tmp_54.with_mut(|__v: &mut Stream| __v.put((__tmp_57)));
                (__tmp_54).clone()
            }
        },
    ) {
        (__tmp_53,) => {
            __tmp_53.with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(mut w, (CxxVector<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> ), |w| { temporary!(__tmp_58: Value<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));CxxVector::construct((w), ((temporary!(__tmp_58, std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_2(__tmp_58.as_pointer(), ( field_ptr!(r .as_pointer() , __base) ) ) )).bind_lvalue_const(),))  });
    CxxVector::emplace_back(
        (&mut w),
        (
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(1))).as_pointer()),
            Ptr::<i8>::from_string_literal(b"x"),
        ),
    );
    {
        temporary!(__tmp_60: Value<std_pmr_polymorphic_allocator_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_59 = {
                    ({
                        temporary!(
                            __tmp_60 = Rc::new(RefCell::new(
                                ({
                                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind((( { get_34 ( LvalueRef ::bind ( (w ).element((0_usize )) ) , ) } ) ).as_pointer() ) , )
                                })
                            ))
                        );
                        operator_eq_73(
                            LvalueRef::bind(__tmp_60.as_pointer()),
                            LvalueRef::bind(a.as_pointer()),
                        )
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_59)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn raw_address_120(object: LvalueRef<T>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn construct_at_117(
    mut location: Ptr<T>,
    args_1: RvalueRef<std_allocator_arg_t>,
    args_2: LvalueRef<Const<CxxAllocator<i32>>>,
    args_3: RvalueRef<i32>,
) -> Ptr<T> {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p =
                ({ raw_address_120(LvalueRef::bind((location).clone())) }).reinterpret_cast::<T>();
            T::constructor_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                LvalueRef::bind((args_2).clone()),
                (args_3.read()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn allocator_traits_allocate_90(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut size: usize,
) -> Ptr<i8> {
    let allocator = allocator.as_pointer();
    return ({
        std_pmr_polymorphic_allocator_char_::allocate(LvalueRef::bind((allocator).clone()), size)
    });
}
pub fn allocator_traits_deallocate_92(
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
pub fn __allocator_construct_121(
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
pub fn allocator_traits_construct_91(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut object: Ptr<i8>,
) {
    let allocator = allocator.as_pointer();
    ({ __allocator_construct_121(0, LvalueRef::bind((allocator).clone()), (object).clone()) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct cpp2rust_library_pair_indexes_0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct cpp2rust_library_pair_indexes_0__1__2_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct cpp2rust_library_pair_indexes_0__1_ {}
pub fn pair_piecewise_122(
    __return: Ptr<(Value<i32>, Value<T>)>,
    first: LvalueRef<std_tuple_int_refref_>,
    second: LvalueRef<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_>,
    mut _a2: cpp2rust_library_pair_indexes_0_,
    mut _a3: cpp2rust_library_pair_indexes_0__1__2_,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write(
            (({ get_29(LvalueRef::bind((first).clone())) })
                .as_pointer()
                .read()),
        );
        T::constructor_1(
            (__return.clone()).with(|__p| __p.1.as_pointer()),
            {
                (*({ get_26(LvalueRef::bind((second).clone())) })
                    .as_pointer()
                    .upgrade()
                    .deref())
            },
            LvalueRef::bind(({ get_27(LvalueRef::bind((second).clone())) }).const_cast()),
            (({ get_28(LvalueRef::bind((second).clone())) })
                .as_pointer()
                .read()),
        );
    };
    return;
}
pub fn pair_piecewise_123(
    __return: Ptr<(Value<i32>, Value<Vec<i8>>)>,
    first: LvalueRef<std_tuple_int_refref_>,
    second: LvalueRef<std_tuple_int_refref__char_refref_>,
    mut _a2: cpp2rust_library_pair_indexes_0_,
    mut _a3: cpp2rust_library_pair_indexes_0__1_,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write(
            (({ get_29(LvalueRef::bind((first).clone())) })
                .as_pointer()
                .read()),
        );
        ((__return.clone()).with(|__p| __p.1.as_pointer())).write({
            let mut __tmp_61 = {
                ((({ get_35(LvalueRef::bind((second).clone())) })
                    .as_pointer()
                    .read()) as usize)
            };
            vec![
                (({ get_36(LvalueRef::bind((second).clone()),) })
                    .as_pointer()
                    .read());
                (__tmp_61) as usize
            ]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>()
        });
    };
    return;
}
pub fn pair_construct_55(
    __return: Ptr<(Value<i32>, Value<T>)>,
    mut _a0: std_piecewise_construct_t,
    first: std_tuple_int_refref_,
    second: std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_,
) {
    let first: Value<std_tuple_int_refref_> = Rc::new(RefCell::new(first));
    let second: Value<std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_> =
        Rc::new(RefCell::new(second));
    ({
        pair_piecewise_122(
            __return.clone(),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(second.as_pointer()),
            <cpp2rust_library_pair_indexes_0_>::default(),
            <cpp2rust_library_pair_indexes_0__1__2_>::default(),
        )
    });
    return;
}
pub fn pair_construct_101(
    __return: Ptr<(Value<i32>, Value<Vec<i8>>)>,
    mut _a0: std_piecewise_construct_t,
    first: std_tuple_int_refref_,
    second: std_tuple_int_refref__char_refref_,
) {
    let first: Value<std_tuple_int_refref_> = Rc::new(RefCell::new(first));
    let second: Value<std_tuple_int_refref__char_refref_> = Rc::new(RefCell::new(second));
    ({
        pair_piecewise_123(
            __return.clone(),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(second.as_pointer()),
            <cpp2rust_library_pair_indexes_0_>::default(),
            <cpp2rust_library_pair_indexes_0__1_>::default(),
        )
    });
    return;
}
pub fn char_traits_eq_89(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ((a.read()) as i32) } == { ((b.read()) as i32) });
}
pub fn char_traits_lt_83(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ (((a.read()) as u8) as i32) } < { (((b.read()) as u8) as i32) });
    }
    panic!("ub: non-void function does not return a value")
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , (RvalueRef<i32 >,Ptr< i8 > ,), OrphanRuleMarker> for std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { fn emplace_construct ( a: LvalueRef<std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, p: Ptr< Self > , __args: (RvalueRef<i32 >,Ptr< i8 > ,) ) { let (args_2,args_3,) = __args; let a = a.as_pointer(); let args_2 = args_2.as_pointer(); & ( ( { std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::construct_14_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______int_const_char__ref_arr2arr ( LvalueRef::bind((a ).clone()) , (p ).clone() , RvalueRef ::bind ( (args_2 ).clone() ) , (args_3 ).clone() , ) } ) ) ;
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
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type IndirectionResult = LvalueRef<(Value<i32>, Value<Vec<i8>>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<i32>, Value<Vec<i8>>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Cpp17AllocatorDestroy<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > for std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn destroy ( a: LvalueRef<Self >, p: Ptr< std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , ) { let a = a.as_pointer(); & ( ( { Self::destroy_15_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( LvalueRef::bind((a ).clone()) , (p ).clone() , ) } ) ) ;
} }
impl Cpp17Allocator for std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { type ValueType = std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ; type DifferenceType = isize ; type SizeType = usize ; type PropagateOnContainerCopyAssignment = FalseType ; type PropagateOnContainerMoveAssignment = FalseType ; type PropagateOnContainerSwap = FalseType ; type IsAlwaysEqual = FalseType ; fn allocate ( a: LvalueRef<Self >, n: usize , ) -> Ptr< std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > { let a = a.as_pointer(); ( { Self::allocate ( LvalueRef::bind((a ).clone()) , n , ) } ) } fn deallocate ( a: LvalueRef<Self >, p: Ptr< std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , n: usize , ) { let a = a.as_pointer(); & ( ( { Self::deallocate ( LvalueRef::bind((a ).clone()) , (p ).clone() , n , ) } ) ) ;
} fn select_on_container_copy_construction ( __return: Ptr< Self > , a: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); __return .write ( ( { Self::select_on_container_copy_construction ( LvalueRef::bind((a ).clone()) , ) } ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Cpp17AllocatorConstruct<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , (RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,)> for std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn construct ( a: LvalueRef<Self >, p: Ptr< std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , __args: (RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,) ) { let (args,) = __args; let a = a.as_pointer(); let args = args.as_pointer(); & ( ( { Self::construct_14_class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______class_std_tuple_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( LvalueRef::bind((a ).clone()) , (p ).clone() , RvalueRef ::bind ( (args ).clone() ) , ) } ) ) ;
} fn construct_at ( __return: Ptr< std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ > , a: LvalueRef<Self >, __args: (RvalueRef<std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >,) ) { let (args,) = __args; let a = a.as_pointer(); let args = args.as_pointer(); std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_5(__return.clone(), RvalueRef::bind((args ).clone() )) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_pmr_polymorphic_allocator_char_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_pmr_polymorphic_allocator_std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_5(__return.clone(), RvalueRef::bind((args ).clone() )) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_pmr_polymorphic_allocator_char_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_tuple_const_char_ptr_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_const_char_ptr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_const_char_ptr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_const_char_ptr_::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::copy_assign is never defined") } }
impl MoveAssignable for std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::move_assign is never defined") } }
impl CopyAssignable for std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::copy_assign is never defined") } }
impl MoveAssignable for std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_tuple_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::move_assign is never defined") } }
impl CopyAssignable for std_tuple_int_refref_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_refref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_refref__char_refref_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__char_refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_refref__char_refref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__char_refref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_refref__int_refref__const_std_allocator_int__ref_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int_refref__int_refref__const_std_allocator_int__ref_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_int_refref__int_refref__const_std_allocator_int__ref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int_refref__int_refref__const_std_allocator_int__ref_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::copy_assign is never defined") } }
impl MoveAssignable for std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple_std_piecewise_construct_t__std_tuple_int_refref___std_tuple_std_allocator_arg_t__const_std_allocator_int__ref__int_refref__::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = piecewise_construct_0.with(|_| ());
    let _ = allocator_arg_2.with(|_| ());
    let _ = value_3.with(|_| ());
    let _ = npos_86.with(|_| ());
    let _ = memory_order_seq_cst_93.with(|_| ());
}
