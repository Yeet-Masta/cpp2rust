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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_1_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_2_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_3_ {}
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_1_> =
        Rc::new(RefCell::new(<std_in_place_index_t_1_>::default()));
);
thread_local!(
    pub static in_place_index_2: Value<std_in_place_index_t_2_> =
        Rc::new(RefCell::new(<std_in_place_index_t_2_>::default()));
);
thread_local!(
    pub static in_place_index_3: Value<std_in_place_index_t_3_> =
        Rc::new(RefCell::new(<std_in_place_index_t_3_>::default()));
);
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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Value_>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Value_>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<Value_>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Value_>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Value_>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<Value_>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
pub fn __invoke_4(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<std_monostate>>) {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<std_monostate>>)>(0)
                .call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __invoke_5(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<std_shared_ptr_Closure_>>) {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<std_shared_ptr_Closure_>>)>(1)
                .call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __invoke_6(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<Vec<i8>>>) {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<Vec<i8>>>)>(2)
                .call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __invoke_7(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<f64>>) {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<f64>>)>(3)
                .call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__::constructor_2_1(__p.clone(), {  *args_1.upgrade().deref()   }, LvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>>>,
    args: LvalueRef<Const<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>>,
) -> Ptr<
    std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___,
> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>>,
    args: LvalueRef<Const<(Value<Vec<i8>>, Value<Value_>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>>,
    args: RvalueRef<(Value<Vec<i8>>, Value<Value_>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>>>,
    args: RvalueRef<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>,
) -> Ptr<
    std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___,
> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___::constructor_1_2(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__>,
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
pub fn __cpp2rust_delete_14(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>>>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ >,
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
pub fn __cpp2rust_copied_15(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_16(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_17(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_18(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_19(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_20(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_21(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_22(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_23(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_24(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>>>,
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
pub struct std_less_void_ {}
impl std_less_void_ {
    pub fn operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return {
            operator_lt_25({ (*a.upgrade().deref()).clone() }, {
                basic_string_convert_26(LvalueRef::bind((b).clone()))
            })
        };
    }
    pub fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return {
            operator_lt_27({ basic_string_convert_26(LvalueRef::bind((a).clone())) }, {
                (*b.upgrade().deref()).clone()
            })
        };
    }
    pub fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___Value_ {}
impl std___cpp2rust_key_of_map_std_basic_string_char___Value_ {
    pub fn key(
        value: LvalueRef<Const<(Value<Vec<i8>>, Value<Value_>)>>,
    ) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double__ {}
impl std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double__ {
    pub fn key(
        value: LvalueRef<Const<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>>,
    ) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<Value_>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_13 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_14 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value____std_pair_const_std_basic_string_char___Value___std_allocator_std_pair_const_std_basic_string_char___Value___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double_____std_pair_const_std_basic_string_char___double__ptr__double__double____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<Vec<i8>>, Value<Value_>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<Value_>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ {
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
            Value_::constructor_1((field_ptr!(this, value)).with(|__p| __p.1.as_pointer()));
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
#[derive(CppRecord, Destructible)]
#[byte_size(104)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(72)]
    pub value: (Value<Vec<i8>>, Value<Value_>),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(field!(_a0, __base).cloned());
        Constructor::construct(
            field_ptr!(this, value),
            ((field_ptr!(_a0, value)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        move_keyed_pair(
            field_ptr!(this, value),
            (field_ptr!(_a0, value)).bind_rvalue(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
impl
    std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___
{
    pub fn constructor_1_1(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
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
impl
    std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___
{
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: RvalueRef<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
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
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>),
}
impl
    std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___
{
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        move_keyed_pair(
            field_ptr!(this, value),
            (field_ptr!(_a0, value)).bind_rvalue(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
pub fn __cpp2rust_tree_next_29(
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
pub fn __cpp2rust_tree_previous_30(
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
pub fn __cpp2rust_tree_replace_31(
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
pub fn __cpp2rust_tree_rotate_left_32(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_31((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_33(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_31((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_34(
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
                    __cpp2rust_tree_rotate_left_32((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_33((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_33((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_32((header).clone(), (grandparent).clone())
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<Vec<i8>>, Value<Value_>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__, __base))) , value) ) ;
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<Vec<i8>>, Value<Value_>)> {
        let this = this.const_cast();
        return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__, __base))) , value)   ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_>
    {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_29(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ = (  * this .upgrade().deref()   ).clone() ;
        let __rhs = { __cpp2rust_tree_next_29(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<Value_>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<Value_>)>;
    type Reference = LvalueRef<(Value<Vec<i8>>, Value<Value_>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_
{
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<
                std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_,
            >,
        >,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<Value_>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<Value_>)>;
    type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<Value_>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ > { let this = this.as_pointer(); let __rhs =   { __cpp2rust_tree_next_29 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
let __rhs =   { __cpp2rust_tree_next_29 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(field!(other, __link_).cloned() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ { pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) > { let this = this.const_cast(); return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___, __base))) , value)   ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_ne_35(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_36(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_37(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_void_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<Value_>)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_void_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_15 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_0 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_35 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___struct_Value_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___Value_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__, __base))) , value) ) , ) }   ).const_cast() ) ;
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
left =   { std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_30 ( (parent ).clone() , ) }   ;
} return if   { std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___Value_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_34 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___Value_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___Value_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_2,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___struct_Value__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn find_66_class_std_basic_string_view_char__struct_std_less_void__struct_std___is_transparent ( this: LvalueRef<Self> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__find_83_class_std_basic_string_view_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __new_77_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return   { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___struct_Value__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<Value_>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___struct_Value_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<Value_>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___Value__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_view_char__ref ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __find_83_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__lower_bound_81_class_std_basic_string_view_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
return if (  { (bound ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_void_ :: operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__key ( (bound ).clone() , ) }   ).const_cast() ) , ) }   ) { field!(this , header_).cloned() } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_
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
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<FnPtr<fn(f64, f64) -> f64>>)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::insert_43_const_struct_std_pair_const_class_std_basic_string_char___double__ptr__double__double___ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_16 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_>, Value<bool>) > , value: LvalueRef<Const<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___double__ptr__double__double___ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ , value: LvalueRef<Const<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { let this = this.as_pointer(); let value = value.const_cast(); { return { temporary!(__tmp_3: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_3,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::insert_37 ( LvalueRef::bind(this.clone()) , __tmp_3.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } pub fn find_57 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ { let this = this.const_cast(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__find_83_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ > , ) { let this = this.const_cast();   { __cpp2rust_delete_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_4 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_37 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_4.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_5: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___double__ptr__double__double__ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___, __base))) , value) ) , ) }   ).const_cast() ) ;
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
left =   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_30 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_34 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_6: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_6,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_6.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___double__ptr__double__double___ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_const_struct_std_pair_const_class_std_basic_string_char___double__ptr__double__double___ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) > , mut last : Ptr< (Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  { { { temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::insert_40 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (first ).clone() ) , ) }   } ;
} first . prefix_inc () ;
} } fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___double__ptr__double__double___ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___double__ptr__double__double__ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ptr__double__double___ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __find_83_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
return if (  { (bound ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__key ( (bound ).clone() , ) }   ).const_cast() ) , ) }   ) { field!(this , header_).cloned() } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___Value__std_less_void___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_void_,
}
impl std_map_std_basic_string_char___Value__std_less_void___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_ , }
impl std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_4 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<Value_ > { let this = this.as_pointer(); let key = key.const_cast(); return LvalueRef ::bind ( { temporary!(__tmp_9: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_8: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(( *( *temporary!(__tmp_9,   { std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___::try_emplace_10 ( LvalueRef::bind(this.clone()) , __tmp_9.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_10 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_>, Value<bool>) > , key: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let key = key.const_cast();   { std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___::__try_emplace_18_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} fn __try_emplace_18_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_>, Value<bool>) > , key: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_10: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_10 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::__new_77_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_10.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___double__ptr__double__double___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___double__ptr__double__double___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_ , }
impl std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>)> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Node_ {}
impl std_default_delete_Node_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Node>) {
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
pub struct std_default_delete_List_ {}
impl std_default_delete_List_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<List>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(32usize > 0_usize, "sizeof(T) > 0");;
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
pub struct std_default_delete_Str_ {}
impl std_default_delete_Str_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Str>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(40usize > 0_usize, "sizeof(T) > 0");;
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
pub struct std_default_delete_Num_ {}
impl std_default_delete_Num_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Num>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(16usize > 0_usize, "sizeof(T) > 0");;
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
pub struct std_default_delete_Var_ {}
impl std_default_delete_Var_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Var>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(40usize > 0_usize, "sizeof(T) > 0");;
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
impl std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Node>,
        _a1: LvalueRef<std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
impl std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        mut p: Ptr<Node>,
        _a1: LvalueRef<std___unique_ptr_data_List_ptr__std_default_delete_List___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
impl std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        mut p: Ptr<Node>,
        _a1: LvalueRef<std___unique_ptr_data_Str_ptr__std_default_delete_Str___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
impl std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_ {
    pub fn constructor_4_4(
        this: Ptr<Self>,
        mut p: Ptr<Node>,
        _a1: LvalueRef<std___unique_ptr_data_Num_ptr__std_default_delete_Num___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
impl std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_ {
    pub fn constructor_4_5(
        this: Ptr<Self>,
        mut p: Ptr<Node>,
        _a1: LvalueRef<std___unique_ptr_data_Var_ptr__std_default_delete_Var___true_>,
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
pub struct std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Node>,
}
impl std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_ {
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Node>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Node_> =
            Rc::new(RefCell::new(<std_default_delete_Node_>::default()));
        std_default_delete_Node_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_List_ptr__std_default_delete_List___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<List>,
}
impl std___unique_ptr_data_List_ptr__std_default_delete_List___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<List>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<List>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_List_> =
            Rc::new(RefCell::new(<std_default_delete_List_>::default()));
        std_default_delete_List_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Str_ptr__std_default_delete_Str___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Str>,
}
impl std___unique_ptr_data_Str_ptr__std_default_delete_Str___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Str>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Str>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Str_> =
            Rc::new(RefCell::new(<std_default_delete_Str_>::default()));
        std_default_delete_Str_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Num_ptr__std_default_delete_Num___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Num>,
}
impl std___unique_ptr_data_Num_ptr__std_default_delete_Num___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Num>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Num>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Num_> =
            Rc::new(RefCell::new(<std_default_delete_Num_>::default()));
        std_default_delete_Num_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Var_ptr__std_default_delete_Var___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Var>,
}
impl std___unique_ptr_data_Var_ptr__std_default_delete_Var___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Var>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Var>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Var_> =
            Rc::new(RefCell::new(<std_default_delete_Var_>::default()));
        std_default_delete_Var_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_Node__std_default_delete_Node__ {
    pub fn constructor_7_1(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_List__std_default_delete_List__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_::constructor_4_2(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_List__std_default_delete_List__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
}
impl std_unique_ptr_Node__std_default_delete_Node__ {
    pub fn constructor_7_2(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Str__std_default_delete_Str__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_::constructor_4_3(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_Str__std_default_delete_Str__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
}
impl std_unique_ptr_Node__std_default_delete_Node__ {
    pub fn constructor_7_3(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Num__std_default_delete_Num__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_::constructor_4_4(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_Num__std_default_delete_Num__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
}
impl std_unique_ptr_Node__std_default_delete_Node__ {
    pub fn constructor_7_4(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Var__std_default_delete_Var__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_::constructor_4_5(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_Var__std_default_delete_Var__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Node__std_default_delete_Node__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_,
}
impl std_unique_ptr_Node__std_default_delete_Node__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Node__std_default_delete_Node__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_Node__std_default_delete_Node__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Node> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Node> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<Node> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Node> {
        let this = this.as_pointer();
        let mut p: Ptr<Node> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Node>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Node__std_default_delete_Node__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Node_ptr__std_default_delete_Node___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Node>::null());
    }
}
impl std_unique_ptr_List__std_default_delete_List__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<List>) {
        std___unique_ptr_data_List_ptr__std_default_delete_List___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_List__std_default_delete_List__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_List_ptr__std_default_delete_List___true_,
}
impl std_unique_ptr_List__std_default_delete_List__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<List> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<List> {
        let this = this.as_pointer();
        let mut p: Ptr<List> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<List>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_List__std_default_delete_List__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_List_ptr__std_default_delete_List___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<List>::null());
    }
}
impl std_unique_ptr_Str__std_default_delete_Str__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Str>) {
        std___unique_ptr_data_Str_ptr__std_default_delete_Str___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Str__std_default_delete_Str__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Str_ptr__std_default_delete_Str___true_,
}
impl std_unique_ptr_Str__std_default_delete_Str__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<Str> {
        let this = this.as_pointer();
        let mut p: Ptr<Str> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Str>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Str__std_default_delete_Str__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Str_ptr__std_default_delete_Str___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Str>::null());
    }
}
impl std_unique_ptr_Num__std_default_delete_Num__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Num>) {
        std___unique_ptr_data_Num_ptr__std_default_delete_Num___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Num__std_default_delete_Num__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Num_ptr__std_default_delete_Num___true_,
}
impl std_unique_ptr_Num__std_default_delete_Num__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<Num> {
        let this = this.as_pointer();
        let mut p: Ptr<Num> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Num>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Num__std_default_delete_Num__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Num_ptr__std_default_delete_Num___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Num>::null());
    }
}
impl std_unique_ptr_Var__std_default_delete_Var__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Var>) {
        std___unique_ptr_data_Var_ptr__std_default_delete_Var___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Var__std_default_delete_Var__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Var_ptr__std_default_delete_Var___true_,
}
impl std_unique_ptr_Var__std_default_delete_Var__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<Var> {
        let this = this.as_pointer();
        let mut p: Ptr<Var> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Var>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Var__std_default_delete_Var__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Var_ptr__std_default_delete_Var___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Var>::null());
    }
}
pub fn make_unique_38(__return: Ptr<std_unique_ptr_List__std_default_delete_List__>) {
    std_unique_ptr_List__std_default_delete_List__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<List as ZeroInitialization>::zero_init());
        List::constructor_1(__p.clone());
        __p
    });
    return;
}
pub fn make_unique_39(
    __return: Ptr<std_unique_ptr_Str__std_default_delete_Str__>,
    args: RvalueRef<Vec<i8>>,
) {
    let args = args.as_pointer();
    {
        temporary!(__tmp_11: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_unique_ptr_Str__std_default_delete_Str__::constructor_3_1(__return.clone(), {
            let __p = Ptr::alloc(<Str as ZeroInitialization>::zero_init());
            Str::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_11 = Rc::new(RefCell::new(
                        args.with_mut(|__v: &mut Vec<i8>| __v.take_chars())
                    ))
                )),
            );
            __p
        })
    };
    return;
}
pub fn make_unique_40(
    __return: Ptr<std_unique_ptr_Num__std_default_delete_Num__>,
    args: LvalueRef<f64>,
) {
    let args = args.as_pointer();
    std_unique_ptr_Num__std_default_delete_Num__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Num as ZeroInitialization>::zero_init());
        Num::constructor_1(__p.clone(), args.read());
        __p
    });
    return;
}
pub fn make_unique_41(
    __return: Ptr<std_unique_ptr_Var__std_default_delete_Var__>,
    args: RvalueRef<Vec<i8>>,
) {
    let args = args.as_pointer();
    {
        temporary!(__tmp_12: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_unique_ptr_Var__std_default_delete_Var__::constructor_3_1(__return.clone(), {
            let __p = Ptr::alloc(<Var as ZeroInitialization>::zero_init());
            Var::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_12 = Rc::new(RefCell::new(
                        args.with_mut(|__v: &mut Vec<i8>| __v.take_chars())
                    ))
                )),
            );
            __p
        })
    };
    return;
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
    pub fn operator_ne(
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
        }) != 0;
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
pub struct std_bad_cast {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_cast {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_cast>(c"St8bad_cast"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_cast>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_cast::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_cast>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_cast {
    fn delete_virtual(__p: Ptr<std_bad_cast>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_cast {
    fn destroy_virtual(this: LvalueRef<std_bad_cast>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_cast {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_cast");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_cast>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_cast>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
}
impl std_shared_ptr_Env_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Env>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write({ std_shared_ptr_Env_::__new_block_39_struct_Env((p).clone(), FalseType) });
        {
            std_shared_ptr_Env_::__share_this_43_struct_Env(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl std_shared_ptr_Env_ {
    pub fn constructor_8_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_Env_>>,
        mut p: Ptr<Env>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
}
impl std_shared_ptr_Env_ {
    pub fn constructor_13_3(this: Ptr<Self>, other: LvalueRef<Const<std_weak_ptr_Env_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        if !({ std___control_block::acquire_used(field!(this, block_).cloned()) }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_bad_weak_ptr as ZeroInitialization>::zero_init());
                    std_bad_weak_ptr::constructor_1(__p.clone());
                    __p
                },
                "bad_weak_ptr",
                [
                    ("St12bad_weak_ptr", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_Env_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Env>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_Env_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: AnyPtr) {
        field!(this, pointer_).write(Ptr::<Env>::null());
        field!(this, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn constructor_9(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_Env_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_11(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_Env_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<Env>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_Env_>) {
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
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<Env> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Env> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, pointer_).cloned());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Env> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    fn __new_block_39_struct_Env(mut p: Ptr<Env>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(56usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___pointer_block_Env_ as ZeroInitialization>::zero_init());
                    std___pointer_block_Env_::constructor_1(__p.clone(), (p).clone());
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
    fn __share_41_struct_Env_class_std_enable_shared_from_this_struct_Env_(
        this: LvalueRef<Self>,
        mut p: Ptr<Env>,
        _a1: FalseType,
        mut _a2: i32,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        let mut base: Ptr<std_enable_shared_from_this_Env_> =
            { __shared_from_this_base_42((p).map_non_null(|__p| field_ptr!(__p, __base))) };
        if !((base).is_null()) {
            {
                temporary!(__tmp_13: Value<std_shared_ptr_Env_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __object = (base).clone();
                    temporary!(
                        __tmp_13,
                        std_shared_ptr_Env_::constructor_8_2(
                            __tmp_13.as_pointer(),
                            LvalueRef::bind((this).clone()),
                            (p).clone()
                        )
                    );
                    std_enable_shared_from_this_Env_::__share_5_struct_Env(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(__tmp_13.as_pointer()),
                    )
                }
            };
        }
    }
    fn __share_this_43_struct_Env(this: LvalueRef<Self>, mut p: Ptr<Env>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_Env_::__share_41_struct_Env_class_std_enable_shared_from_this_struct_Env_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0,
            )
        };
    }
}
impl Destructible for std_shared_ptr_Env_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_Env_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_Env_>>,
    ) -> LvalueRef<std_shared_ptr_Env_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_14: Value<std_shared_ptr_Env_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_Env_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_14,
                        std_shared_ptr_Env_::constructor_9(
                            __tmp_14.as_pointer(),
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
impl MoveAssignable for std_shared_ptr_Env_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_Env_>,
    ) -> LvalueRef<std_shared_ptr_Env_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_15: Value<std_shared_ptr_Env_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_Env_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_15,
                        std_shared_ptr_Env_::constructor_11(
                            __tmp_15.as_pointer(),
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
impl Default for std_shared_ptr_Env_ {
    fn default() -> Self {
        {
            std_shared_ptr_Env_ {
                pointer_: Ptr::<Env>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_shared_ptr_Closure_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Closure>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write({
            std_shared_ptr_Closure_::__new_block_39_struct_Closure((p).clone(), FalseType)
        });
        {
            std_shared_ptr_Closure_::__share_this_43_struct_Closure(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_Closure_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Closure>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_Closure_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_9(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_Closure_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_11(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_Closure_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<Closure>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_Closure_>) {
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
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Closure> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    fn __new_block_39_struct_Closure(
        mut p: Ptr<Closure>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(48usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p = Ptr::alloc(
                        <std___pointer_block_Closure_ as ZeroInitialization>::zero_init(),
                    );
                    std___pointer_block_Closure_::constructor_1(__p.clone(), (p).clone());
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
    fn __share_42_struct_Closure_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Closure>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_struct_Closure(this: LvalueRef<Self>, mut p: Ptr<Closure>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_Closure_::__share_42_struct_Closure_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_Closure_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_Closure_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_Closure_>>,
    ) -> LvalueRef<std_shared_ptr_Closure_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_16: Value<std_shared_ptr_Closure_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_Closure_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_16,
                        std_shared_ptr_Closure_::constructor_9(
                            __tmp_16.as_pointer(),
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
impl MoveAssignable for std_shared_ptr_Closure_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_Closure_>,
    ) -> LvalueRef<std_shared_ptr_Closure_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_17: Value<std_shared_ptr_Closure_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_Closure_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_17,
                        std_shared_ptr_Closure_::constructor_11(
                            __tmp_17.as_pointer(),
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
impl Default for std_shared_ptr_Closure_ {
    fn default() -> Self {
        {
            std_shared_ptr_Closure_ {
                pointer_: Ptr::<Closure>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_const_Env_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Env>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_const_Env_ {}
impl std_weak_ptr_Env_ {
    pub fn constructor_4_1(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_Env_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire_weak(field!(this, block_).cloned())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_weak_ptr_Env_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Env>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_weak_ptr_Env_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_weak_ptr_Env_>) {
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
    pub fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return if (field!(this, block_).cloned()).is_null() {
            0_i64
        } else {
            ::libcc2rs::atomic_load(field_ptr!(field!(this, block_).cloned(), uses))
        };
    }
    pub fn expired(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_weak_ptr_Env_::use_count(LvalueRef::bind(this.clone())) }) == 0_i64;
    }
    pub fn operator_assign_10_struct_Env_void(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_Env_>>,
    ) -> LvalueRef<std_weak_ptr_Env_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_18: Value<std_weak_ptr_Env_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_weak_ptr_Env_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_18,
                        std_weak_ptr_Env_::constructor_4_1(
                            __tmp_18.as_pointer(),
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
impl Destructible for std_weak_ptr_Env_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release_weak(field!(this, block_).cloned())
        };
    }
}
impl Default for std_weak_ptr_Env_ {
    fn default() -> Self {
        {
            std_weak_ptr_Env_ {
                pointer_: Ptr::<Env>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_weak_ptr_const_Env_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Env>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_weak_ptr_const_Env_ {}
pub fn __shared_from_this_base_42(
    mut base: Ptr<std_enable_shared_from_this_Env_>,
) -> Ptr<std_enable_shared_from_this_Env_> {
    return base;
}
#[derive(TypeTraits, CppRecord, MoveAssignable)]
#[byte_size(16)]
pub struct std_enable_shared_from_this_Env_ {
    #[offset(0)]
    #[byte_size(16)]
    weak_this_: std_weak_ptr_Env_,
}
impl std_enable_shared_from_this_Env_ {
    pub fn shared_from_this_1(this: LvalueRef<Self>, __return: Ptr<std_shared_ptr_Env_>) {
        let this = this.as_pointer();
        std_shared_ptr_Env_::constructor_13_3(
            __return.clone(),
            LvalueRef::bind(field_ptr!(this, weak_this_)),
        );
        return;
    }
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_enable_shared_from_this_Env_>>) {
        let _a0 = _a0.const_cast();
        field!(this, weak_this_).write(<std_weak_ptr_Env_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, weak_this_)));
            }
        });
    }
    pub fn __share_5_struct_Env(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_shared_ptr_Env_>>,
    ) {
        let this = this.const_cast();
        let p = p.const_cast();
        if { std_weak_ptr_Env_::expired(LvalueRef::bind(field_ptr!(this, weak_this_))) } {
            std_weak_ptr_Env_::operator_assign_10_struct_Env_void(
                LvalueRef::bind(field_ptr!(this, weak_this_)),
                LvalueRef::bind((p).clone()),
            );
        }
    }
}
impl CopyAssignable for std_enable_shared_from_this_Env_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_enable_shared_from_this_Env_>>,
    ) -> LvalueRef<std_enable_shared_from_this_Env_> {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for std_enable_shared_from_this_Env_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, weak_this_)));
    }
}
impl Default for std_enable_shared_from_this_Env_ {
    fn default() -> Self {
        {
            std_enable_shared_from_this_Env_ {
                weak_this_: <std_weak_ptr_Env_>::default(),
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
#[byte_size(8)]
pub struct std_bad_weak_ptr {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_weak_ptr {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_weak_ptr>(c"St12bad_weak_ptr"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_weak_ptr>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_weak_ptr::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_weak_ptr>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_weak_ptr {
    fn delete_virtual(__p: Ptr<std_bad_weak_ptr>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    fn destroy_virtual(this: LvalueRef<std_bad_weak_ptr>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"bad_weak_ptr");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_weak_ptr>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_weak_ptr>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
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
pub struct std___pointer_block_Env_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<Env>,
}
impl std___pointer_block_Env_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Env_>(c"St15__pointer_blockI3EnvE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_Env_>(offset_of_field!(
                std___pointer_block_Env_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Env_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_Env_>(offset_of_field!(
                std___pointer_block_Env_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_Env_>(offset_of_field!(
                std___pointer_block_Env_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_Env_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_Env_>(offset_of_field!(
                    std___pointer_block_Env_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_Env_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_Env_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_Env_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Env_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_Env_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Env_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Env>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Env_::__VTABLE_0));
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
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_Env_>>) {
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
            .write(VPtr::new(&std___pointer_block_Env_::__VTABLE_0));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_Env_>) {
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
            .write(VPtr::new(&std___pointer_block_Env_::__VTABLE_0));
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
pub struct std___pointer_block_Closure_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<Closure>,
}
impl std___pointer_block_Closure_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Closure_>(c"St15__pointer_blockI7ClosureE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_Closure_>(offset_of_field!(
                std___pointer_block_Closure_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Closure_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_Closure_>(offset_of_field!(
                std___pointer_block_Closure_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_Closure_>(offset_of_field!(
                std___pointer_block_Closure_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_Closure_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_Closure_>(
                    offset_of_field!(std___pointer_block_Closure_, __base),
                ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_Closure_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_Closure_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_Closure_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Closure_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_Closure_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Closure_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Closure>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Closure_::__VTABLE_0));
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
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_Closure_>>) {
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
            .write(VPtr::new(&std___pointer_block_Closure_::__VTABLE_0));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_Closure_>) {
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
            .write(VPtr::new(&std___pointer_block_Closure_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_Env_ {}
impl std_shared_ptr_Env_ {}
impl std_shared_ptr_Env_ {}
impl std_shared_ptr_Closure_ {}
impl std_weak_ptr_Env_ {}
pub fn make_shared_43(__return: Ptr<std_shared_ptr_Env_>, args: RvalueRef<std_shared_ptr_Env_>) {
    let args = args.as_pointer();
    let mut p: Ptr<Env> = {
        temporary!(__tmp_19: Value<std_shared_ptr_Env_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = Ptr::alloc(<Env as ZeroInitialization>::zero_init());
            Env::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_19,
                    std_shared_ptr_Env_::constructor_11(
                        __tmp_19.as_pointer(),
                        RvalueRef::bind((args).clone())
                    )
                )),
            );
            __p
        }
    };
    std_shared_ptr_Env_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn make_shared_44(__return: Ptr<std_shared_ptr_Closure_>) {
    let mut p: Ptr<Closure> = {
        let __p = Ptr::alloc(<Closure as ZeroInitialization>::zero_init());
        Closure::constructor_1(__p.clone());
        __p
    };
    std_shared_ptr_Closure_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn make_shared_45(__return: Ptr<std_shared_ptr_Env_>) {
    let mut p: Ptr<Env> = {
        temporary!(__tmp_20: Value<std_shared_ptr_Env_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = Ptr::alloc(<Env as ZeroInitialization>::zero_init());
            Env::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_20,
                    std_shared_ptr_Env_::constructor_2(
                        __tmp_20.as_pointer(),
                        Ptr::<()>::null().to_any()
                    )
                )),
            );
            __p
        }
    };
    std_shared_ptr_Env_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
thread_local!(
    pub static npos_46: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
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
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, size_).read() == 0_usize;
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut pos: usize) -> LvalueRef<Const<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize));
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn remove_prefix(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        {
            let _ptr = field!(this, data_);
            _ptr.write(_ptr.read() + n)
        };
        field!(this, size_).write({ (field!(this, size_).read()).wrapping_sub(n) });
    }
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        if pos > field!(this, size_).read() {
            {
                throwing___throw_out_of_range_47(Ptr::<i8>::from_string_literal(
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
    pub fn compare_28(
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
                        char_traits_lt_48(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_48(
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
    pub fn find_44(this: LvalueRef<Const<Self>>, c: i8, mut pos: usize) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        'loop_: while pos < field!(this, size_).read() {
            'for_body: {
                if {
                    char_traits_eq_49(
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
    pub fn find_first_of_51(
        this: LvalueRef<Const<Self>>,
        chars: std_basic_string_view_char__std_char_traits_char__,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        let chars: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(chars));
        {
            let mut i: usize = pos;
            'loop_: while i < field!(this, size_).read() {
                'for_body: {
                    if {
                        std_basic_string_view_char__std_char_traits_char__::__has(
                            LvalueRef::bind(chars.as_pointer()),
                            elem!(field!(this, data_).cloned(), i).read(),
                        )
                    } {
                        return i;
                    }
                }
                i.prefix_inc();
            }
        }
        return 18446744073709551615 as usize;
    }
    pub fn find_first_of_54(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i8>,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        return {
            std_basic_string_view_char__std_char_traits_char__::find_first_of_51(
                LvalueRef::bind(this.clone()),
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __v.as_pointer(),
                        (chars).clone(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                pos,
            )
        };
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_21: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_21 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_49(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_21.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __has(this: LvalueRef<Const<Self>>, c: i8) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        {
            let mut i: usize = 0_usize;
            'loop_: while i < field!(this, size_).read() {
                'for_body: {
                    if {
                        char_traits_eq_49(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(c.as_pointer()),
                        )
                    } {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        return false;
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
pub fn operator_lt_25(
    a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    return ({
        std_basic_string_view_char__std_char_traits_char__::compare_28(
            LvalueRef::bind(a.as_pointer()),
            b,
        )
    }) < 0;
}
pub fn operator_lt_27(
    a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    return ({
        std_basic_string_view_char__std_char_traits_char__::compare_28(
            LvalueRef::bind(a.as_pointer()),
            b,
        )
    }) < 0;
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
pub fn __cpp2rust_construct_50(
    object: LvalueRef<std_monostate>,
    args: LvalueRef<Const<std_monostate>>,
) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<std_monostate>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn __cpp2rust_construct_51(object: LvalueRef<f64>, args: LvalueRef<Const<f64>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn __cpp2rust_construct_52(object: LvalueRef<Vec<i8>>, args: LvalueRef<Const<Vec<i8>>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn __cpp2rust_construct_53(
    object: LvalueRef<std_shared_ptr_Closure_>,
    args: LvalueRef<Const<std_shared_ptr_Closure_>>,
) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<std_shared_ptr_Closure_>();
        std_shared_ptr_Closure_::constructor_9(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
}
pub fn __cpp2rust_construct_54(object: LvalueRef<std_monostate>, args: RvalueRef<std_monostate>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<std_monostate>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn __cpp2rust_construct_55(object: LvalueRef<f64>, args: RvalueRef<f64>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn __cpp2rust_construct_56(object: LvalueRef<Vec<i8>>, args: RvalueRef<Vec<i8>>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        __p
    };
}
pub fn __cpp2rust_construct_57(
    object: LvalueRef<std_shared_ptr_Closure_>,
    args: RvalueRef<std_shared_ptr_Closure_>,
) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<std_shared_ptr_Closure_>();
        std_shared_ptr_Closure_::constructor_11(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_variant_access {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_variant_access {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_variant_access>(c"St18bad_variant_access"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_variant_access>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_variant_access::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                    std_bad_variant_access,
                    __base
                )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_variant_access>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_variant_access {
    fn delete_virtual(__p: Ptr<std_bad_variant_access>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_variant_access {
    fn destroy_virtual(this: LvalueRef<std_bad_variant_access>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_variant_access {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::get: wrong index for variant");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_variant_access>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_variant_access>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
}
thread_local!(
    pub static variant_npos_58: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_monostate {}
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub fn construct_1(this: Ptr<Self>) {
        std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_2_1(field_ptr!(this, __base), in_place_index_0 .with(|rc| *rc.borrow()) ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub fn constructor_4_2(this: Ptr<Self>, value: LvalueRef<f64>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_2_2(field_ptr!(this, __base), in_place_index_1 .with(|rc| *rc.borrow()) , LvalueRef::bind((value ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub fn constructor_4_3(this: Ptr<Self>, value: RvalueRef<Vec<i8>>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_2_3(field_ptr!(this, __base), in_place_index_2 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub fn constructor_4_4(this: Ptr<Self>, value: RvalueRef<std_shared_ptr_Closure_>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_2_4(field_ptr!(this, __base), in_place_index_3 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static __trivial_59: Value<bool> =
        Rc::new(RefCell::new((true) && ((true) && ((false) && (false)))));
);
thread_local!(
    static __copies_64: Value<bool> =
        Rc::new(RefCell::new((true) && ((true) && ((true) && (true)))));
);
thread_local!(
    static __moves_69: Value<bool> =
        Rc::new(RefCell::new((true) && ((true) && ((true) && (true)))));
);
thread_local!(
    static __copy_assigns_74: Value<bool> = Rc::new(RefCell::new(
        (true) && ((true) && ((true) && ((true) && (true)))),
    ));
);
thread_local!(
    static __move_assigns_79: Value<bool> = Rc::new(RefCell::new(
        (true) && ((true) && ((true) && ((true) && (true)))),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { #[offset(0)] #[byte_size(40)] pub __base : std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ , }
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let other = other.const_cast();
        std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        {
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__copy_20_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_pointer();
        std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        {
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__move_21_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
        };
    }
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if {
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::valueless_by_exception ( LvalueRef::bind(this.clone()) , )
        } {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
    pub fn emplace_12_0_const_struct_std_monostate_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<std_monostate>>,
    ) -> LvalueRef<std_monostate> {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            {
                std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_0_const_struct_std_monostate_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (args ).clone() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_84(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_1_const_double_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<f64>>,
    ) -> LvalueRef<f64> {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            {
                std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_1_const_double_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (args ).clone() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_85(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_2_class_std_basic_string_char__0(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<i8>>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_2_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_86(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_3_const_class_std_shared_ptr_struct_Closure__ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<std_shared_ptr_Closure_>>,
    ) -> LvalueRef<std_shared_ptr_Closure_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            {
                std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_3_const_class_std_shared_ptr_struct_Closure__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (args ).clone() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_87(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    fn __construct_19_0_const_struct_std_monostate_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<std_monostate>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_50(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_84(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(0_u64 as u8);
    }
    fn __construct_19_1_const_double_ref(this: LvalueRef<Self>, args: LvalueRef<Const<f64>>) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_51(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_85(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __construct_19_2_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<i8>>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_52(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_86(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(2_u64 as u8);
    }
    fn __construct_19_3_const_class_std_shared_ptr_struct_Closure__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<std_shared_ptr_Closure_>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_53(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_87(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(3_u64 as u8);
    }
    fn __construct_19_0_struct_std_monostate(
        this: LvalueRef<Self>,
        args: RvalueRef<std_monostate>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_54(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_84(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(0_u64 as u8);
    }
    fn __construct_19_1_double(this: LvalueRef<Self>, args: RvalueRef<f64>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_55(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_85(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __construct_19_2_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<i8>>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_56(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_86(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(2_u64 as u8);
    }
    fn __construct_19_3_class_std_shared_ptr_struct_Closure_(
        this: LvalueRef<Self>,
        args: RvalueRef<std_shared_ptr_Closure_>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_57(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_87(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(3_u64 as u8);
    }
    fn __copy_20_0(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 0_u64 {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_0_const_struct_std_monostate_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_88 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__copy_20_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __copy_20_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 1_u64 {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_1_const_double_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_89 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__copy_20_2 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __copy_20_2(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 2_u64 {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_2_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_90 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__copy_20_3 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __copy_20_3(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 3_u64 {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_3_const_class_std_shared_ptr_struct_Closure__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_91 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__copy_20_4 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __copy_20_4(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
    fn __move_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 0_u64 {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_0_struct_std_monostate ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_84 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , )
                };
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__move_21_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __move_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 1_u64 {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_1_double ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_85 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , )
                };
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__move_21_2 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __move_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 2_u64 {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_2_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_86 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , )
                };
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__move_21_3 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __move_21_3(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 3_u64 {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__construct_19_3_class_std_shared_ptr_struct_Closure_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_87 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , )
                };
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__move_21_4 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __move_21_4(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
    fn __emplace_copy_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) != 0_u64 {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__emplace_copy_22_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::emplace_12_0_const_struct_std_monostate_ref_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_88 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            }
        }
    }
    fn __emplace_copy_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) != 1_u64 {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__emplace_copy_22_2 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::emplace_12_1_const_double_ref_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_89 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            }
        }
    }
    fn __emplace_copy_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) != 2_u64 {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__emplace_copy_22_3 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            } else {
                {
                    temporary!(__tmp_22: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __object = this.clone();
                        temporary!(
                            __tmp_22 = Rc::new(RefCell::new(
                                (*({
                                    __cpp2rust_alternative_90(LvalueRef::bind(field_ptr!(
                                        field_ptr!(other, __base),
                                        __all
                                    )))
                                })
                                .const_cast()
                                .upgrade()
                                .deref())
                                .clone()
                            ))
                        );
                        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::emplace_12_2_class_std_basic_string_char__0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_22.as_pointer() ) , )
                    }
                };
            }
        }
    }
    fn __emplace_copy_22_3(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) != 3_u64 {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__emplace_copy_22_4 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::emplace_12_3_const_class_std_shared_ptr_struct_Closure__ref_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_91 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            }
        }
    }
    fn __emplace_copy_22_4(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            {
                std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
        }
    }
    fn __assign_23_0(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 0_u64 {
                let __rhs = *({
                    __cpp2rust_alternative_88(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __base),
                        __all
                    )))
                })
                .const_cast()
                .upgrade()
                .deref();
                ({
                    __cpp2rust_alternative_84(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_23_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __assign_23_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
                let __rhs = ({
                    __cpp2rust_alternative_89(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __base),
                        __all
                    )))
                })
                .const_cast()
                .read();
                ({
                    __cpp2rust_alternative_85(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_23_2 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __assign_23_2(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 2_u64 {
                match (
                    ({
                        __cpp2rust_alternative_90(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .const_cast(),
                    ({
                        __cpp2rust_alternative_86(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ) {
                    (__tmp_23, __tmp_24) => {
                        __tmp_24.write({ (*__tmp_23.upgrade().deref()).clone() });
                    }
                };
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_23_3 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __assign_23_3(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 3_u64 {
                {
                    let _other: Ptr<std_shared_ptr_Closure_> = ({
                        __cpp2rust_alternative_91(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .const_cast();
                    assign!(
                        *({
                            __cpp2rust_alternative_87(LvalueRef::bind(field_ptr!(
                                field_ptr!(this, __base),
                                __all
                            )))
                        })
                        .as_pointer() = *_other
                    )
                };
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_23_4 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __assign_23_4(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
    fn __assign_moved_24_0(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 0_u64 {
                let __rhs = *({
                    __cpp2rust_alternative_84(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __base),
                        __all
                    )))
                })
                .as_pointer()
                .upgrade()
                .deref();
                ({
                    __cpp2rust_alternative_84(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_moved_24_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __assign_moved_24_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
                let __rhs = ({
                    __cpp2rust_alternative_85(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __base),
                        __all
                    )))
                })
                .as_pointer()
                .read();
                ({
                    __cpp2rust_alternative_85(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_moved_24_2 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __assign_moved_24_2(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 2_u64 {
                match (
                    ({
                        __cpp2rust_alternative_86(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                    ({
                        __cpp2rust_alternative_86(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ) {
                    (__tmp_25, __tmp_26) => {
                        __tmp_26.write(__tmp_25.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
                    }
                };
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_moved_24_3 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __assign_moved_24_3(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 3_u64 {
                {
                    let _other: Ptr<std_shared_ptr_Closure_> = ({
                        __cpp2rust_alternative_87(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .as_pointer();
                    assign!(
                        *({
                            __cpp2rust_alternative_87(LvalueRef::bind(field_ptr!(
                                field_ptr!(this, __base),
                                __all
                            )))
                        })
                        .as_pointer() = RvalueRef(*_other)
                    )
                };
            } else {
                {
                    std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_moved_24_4 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __assign_moved_24_4(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
}
impl CopyAssignable
    for std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__
{
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) -> LvalueRef<
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
    > {
        let this = this.as_pointer();
        let other = other.const_cast();
        if { field!(field!(this, __base), __index).read() as i32 } == {
            ({ (*other.upgrade().deref()).__base.__index } as i32)
        } {
            {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_23_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
            };
        } else {
            {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__emplace_copy_22_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable
    for std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
        >,
    ) -> LvalueRef<
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
    > {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if { field!(field!(this, __base), __index).read() as i32 } == {
            ({ (*other.upgrade().deref()).__base.__index } as i32)
        } {
            {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__assign_moved_24_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
            };
        } else {
            {
                std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__move_21_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
thread_local!(
    pub static variant_size_v_92: Value<usize> = Rc::new(RefCell::new((4 as u64) as usize));
);
thread_local!(
    pub static __cpp2rust_count_94: Value<usize> = Rc::new(RefCell::new(
        ((true as usize) as usize).wrapping_add(
            ((false as usize) as usize).wrapping_add(
                ((false as usize) as usize)
                    .wrapping_add(((false as usize) as usize).wrapping_add(0_usize) as usize)
                    as usize,
            ) as usize,
        ),
    ));
);
pub fn __cpp2rust_index_among_99() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_100() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_101() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_101() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_102() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_103() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_103() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_104() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_104() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_105() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_105() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    pub static __cpp2rust_moves_into_variant_106: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_108: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_110: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_112: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_is_made_first_113: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((false) && (16usize <= 256_usize)) || (true))
                && (true)
                && (((true) && (true))
                    && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_117: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((false) && (32usize <= 256_usize)) || (true))
                && (true)
                && (((true) && (true))
                    && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_121: Value<bool> = Rc::new(RefCell::new(
        (true)
            || ((((true) && (::std::mem::size_of::<f64>() <= 256_usize)) || (false))
                && (true)
                && (((true) && (true))
                    && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_125: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((true) && (1usize <= 256_usize)) || (false))
                && (true)
                && (((true) && (true))
                    && (((true) && (true)) && (((true) && (true)) && ((true) && (true)))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_63: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_62: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_61: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_60: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
impl std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub  fn construct_1(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , ) { this.write({ let __u: Value<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__> = Rc::new(RefCell::new(<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::first(__u.as_pointer()).write( <std_monostate >::default() ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); } }
impl std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub  fn construct_2(this: Ptr<Self>, mut _a0 : std_in_place_index_t_1_ , args: LvalueRef<f64 >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ as ZeroInitialization>::zero_init()); std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__::construct_1(std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::rest(this.clone()), in_place_index_0 .with(|rc| *rc.borrow()) , LvalueRef::bind((args ).clone() )) ;
} }
impl std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub  fn construct_3(this: Ptr<Self>, mut _a0 : std_in_place_index_t_2_ , args: RvalueRef<Vec<i8> >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ as ZeroInitialization>::zero_init()); std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__::construct_2(std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::rest(this.clone()), in_place_index_1 .with(|rc| *rc.borrow()) , RvalueRef::bind((args ).clone() )) ;
} }
impl std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub  fn construct_4(this: Ptr<Self>, mut _a0 : std_in_place_index_t_3_ , args: RvalueRef<std_shared_ptr_Closure_ >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ as ZeroInitialization>::zero_init()); std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__::construct_3(std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::rest(this.clone()), in_place_index_2 .with(|rc| *rc.borrow()) , RvalueRef::bind((args ).clone() )) ;
} }
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__
{
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub rest: std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__,
}
impl std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub fn none(this: Ptr<Self>) -> Ptr<i8 > { this.reinterpret_cast() } pub fn first(this: Ptr<Self>) -> Ptr<std_monostate > { this.reinterpret_cast() } pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ > { field_ptr!(this, rest) } }
impl std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write({ let __u: Value<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__> = Rc::new(RefCell::new(<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::none(__u.as_pointer()).write( 0_i8 ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); } }
impl Destructible for std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); } }
impl std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: LvalueRef<f64>) {
        let args = args.as_pointer();
        this.write({ let __u: Value<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__> = Rc::new(RefCell::new(<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__::first(__u.as_pointer()).write(  args.read()  ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
impl std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub fn construct_2(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<Vec<i8>>,
    ) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__::construct_1(std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__::rest(this.clone()), in_place_index_0 .with(|rc| *rc.borrow()) , RvalueRef::bind((args ).clone() )) ;
    }
}
impl std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub fn construct_3(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_2_,
        args: RvalueRef<std_shared_ptr_Closure_>,
    ) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__::construct_2(std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__::rest(this.clone()), in_place_index_1 .with(|rc| *rc.borrow()) , RvalueRef::bind((args ).clone() )) ;
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub rest: std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__,
}
impl std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
    pub fn rest(
        this: Ptr<Self>,
    ) -> Ptr<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__> {
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__ {}
impl Destructible
    for std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ {
    pub fn construct_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<Vec<i8>>,
    ) {
        let args = args.as_pointer();
        this.write({ let __u: Value<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__> = Rc::new(RefCell::new(<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__::first(__u.as_pointer()).write( args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
impl std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ {
    pub fn construct_2(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<std_shared_ptr_Closure_>,
    ) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__std_shared_ptr_Closure__::construct_1(
            std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__::rest(
                this.clone(),
            ),
            in_place_index_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub first: Vec<i8>,
    #[object]
    #[offset(0)]
    #[byte_size(16)]
    pub rest: std___cpp2rust_union_false__std_shared_ptr_Closure__,
    #[object]
    __active: ::libcc2rs::ActiveMember,
}
impl std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        this.set_active_member(|u| &u.__active, 1);
        field_ptr!(this, first)
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false__std_shared_ptr_Closure__> {
        this.set_active_member(|u| &u.__active, 2);
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ {}
impl Destructible for std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl std___cpp2rust_union_false__std_shared_ptr_Closure__ {
    pub fn construct_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<std_shared_ptr_Closure_>,
    ) {
        let args = args.as_pointer();
        this.write(
            <std___cpp2rust_union_false__std_shared_ptr_Closure__ as ZeroInitialization>::zero_init(
            ),
        );
        std_shared_ptr_Closure_::constructor_11(
            std___cpp2rust_union_false__std_shared_ptr_Closure__::first(this.clone()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_union_false__std_shared_ptr_Closure__ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(16)]
    pub first: std_shared_ptr_Closure_,
}
impl std___cpp2rust_union_false__std_shared_ptr_Closure__ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<std_shared_ptr_Closure_> {
        field_ptr!(this, first)
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_false__std_shared_ptr_Closure__ {}
impl Destructible for std___cpp2rust_union_false__std_shared_ptr_Closure__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct std___cpp2rust_union_false_ {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_false_ {}
pub fn __cpp2rust_alternative_89(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ >>,
) -> LvalueRef<Const<f64>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_149 ( LvalueRef ::bind ( (std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::rest(all .clone()) ).clone() ) , ) }   ).const_cast() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_149(
    all: LvalueRef<
        Const<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<f64>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_91(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ >>,
) -> LvalueRef<Const<std_shared_ptr_Closure_>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_150 ( LvalueRef ::bind ( (std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::rest(all .clone()) ).clone() ) , ) }   ).const_cast() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_150(
    all: LvalueRef<
        Const<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<std_shared_ptr_Closure_>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_151 ( LvalueRef ::bind ( (std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__::rest(all .clone()) ).clone() ) , ) }   ).const_cast() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_151(
    all: LvalueRef<
        Const<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<std_shared_ptr_Closure_>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_152 ( LvalueRef ::bind ( (std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__::rest(all .clone()) ).clone() ) , ) }   ).const_cast() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_152(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_shared_ptr_Closure__>>,
) -> LvalueRef<Const<std_shared_ptr_Closure_>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_shared_ptr_Closure__::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_90(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ >>,
) -> LvalueRef<Const<Vec<i8>>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_153 ( LvalueRef ::bind ( (std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::rest(all .clone()) ).clone() ) , ) }   ).const_cast() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_153(
    all: LvalueRef<
        Const<std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<Vec<i8>>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_154 ( LvalueRef ::bind ( (std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__::rest(all .clone()) ).clone() ) , ) }   ).const_cast() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_154(
    all: LvalueRef<
        Const<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<Vec<i8>>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__::first(
                all.clone(),
            ))
            .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_88(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ >>,
) -> LvalueRef<Const<std_monostate>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_87(
    all: LvalueRef<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ >,
) -> LvalueRef<std_shared_ptr_Closure_> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_155 ( LvalueRef ::bind ( (std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_155(
    all: LvalueRef<
        std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__,
    >,
) -> LvalueRef<std_shared_ptr_Closure_> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_156 ( LvalueRef ::bind ( (std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_156(
    all: LvalueRef<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__>,
) -> LvalueRef<std_shared_ptr_Closure_> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_157 ( LvalueRef ::bind ( (std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_157(
    all: LvalueRef<std___cpp2rust_union_false__std_shared_ptr_Closure__>,
) -> LvalueRef<std_shared_ptr_Closure_> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_shared_ptr_Closure__::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_84(
    all: LvalueRef<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ >,
) -> LvalueRef<std_monostate> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_85(
    all: LvalueRef<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ >,
) -> LvalueRef<f64> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_158 ( LvalueRef ::bind ( (std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_158(
    all: LvalueRef<
        std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__,
    >,
) -> LvalueRef<f64> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_86(
    all: LvalueRef<std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ >,
) -> LvalueRef<Vec<i8>> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_159 ( LvalueRef ::bind ( (std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_159(
    all: LvalueRef<
        std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__,
    >,
) -> LvalueRef<Vec<i8>> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_160 ( LvalueRef ::bind ( (std___cpp2rust_union_false__double__std_basic_string_char___std_shared_ptr_Closure__::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_160(
    all: LvalueRef<std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__>,
) -> LvalueRef<Vec<i8>> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_basic_string_char___std_shared_ptr_Closure__::first(
                all.clone(),
            ))
            .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub  fn constructor_2_2(this: Ptr<Self>, mut index: std_in_place_index_t_1_ , args: LvalueRef<f64 >, ) { let args = args.as_pointer(); std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::construct_2(field_ptr!(this, __all), index , LvalueRef::bind((args ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
 } }); field!(this, __index).write(  1_u64 as u8   ); } }
impl std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub  fn constructor_2_3(this: Ptr<Self>, mut index: std_in_place_index_t_2_ , args: RvalueRef<Vec<i8> >, ) { let args = args.as_pointer(); std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::construct_3(field_ptr!(this, __all), index , RvalueRef::bind((args ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
 } }); field!(this, __index).write(  2_u64 as u8   ); } }
impl std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub  fn constructor_2_4(this: Ptr<Self>, mut index: std_in_place_index_t_3_ , args: RvalueRef<std_shared_ptr_Closure_ >, ) { let args = args.as_pointer(); std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::construct_4(field_ptr!(this, __all), index , RvalueRef::bind((args ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
 } }); field!(this, __index).write(  3_u64 as u8   ); } }
impl std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub  fn constructor_2_1(this: Ptr<Self>, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::construct_1(field_ptr!(this, __all), index ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
 } }); field!(this, __index).write(  0_u64 as u8   ); } }
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { #[offset(0)] #[byte_size(32)] pub __all : std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ , #[offset(32)] pub __index : u8 , }
impl std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_union_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_1(field_ptr!(this, __all)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
 } }); field!(this, __index).write(  (18446744073709551615 as usize ) as u8   ); } pub fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__destroy_7_0 ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn __destroy_7_0 ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { if   ( field!(this , __index).read() as u64 ) == 0_u64   { ;
;
field!(this , __index) .write(   (18446744073709551615 as usize ) as u8   ) ;
_ = (  { __cpp2rust_alternative_84 ( LvalueRef ::bind ( field_ptr!(this , __all) ) , ) }   ).as_pointer() ;
} else {   { std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__destroy_7_1 ( LvalueRef::bind(this.clone()) , ) }   ;
} } } pub fn __destroy_7_1 ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { if   ( field!(this , __index).read() as u64 ) == 1_u64   { ;
;
field!(this , __index) .write(   (18446744073709551615 as usize ) as u8   ) ;
_ = (  { __cpp2rust_alternative_85 ( LvalueRef ::bind ( field_ptr!(this , __all) ) , ) }   ).as_pointer() ;
} else {   { std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__destroy_7_2 ( LvalueRef::bind(this.clone()) , ) }   ;
} } } pub fn __destroy_7_2 ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { if   ( field!(this , __index).read() as u64 ) == 2_u64   { ;
;
field!(this , __index) .write(   (18446744073709551615 as usize ) as u8   ) ;
Destructible::destroy(ReferenceBinding::bind_lvalue((  { __cpp2rust_alternative_86 ( LvalueRef ::bind ( field_ptr!(this , __all) ) , ) }   ).as_pointer() )) ;
} else {   { std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__destroy_7_3 ( LvalueRef::bind(this.clone()) , ) }   ;
} } } pub fn __destroy_7_3 ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { if   ( field!(this , __index).read() as u64 ) == 3_u64   { ;
;
field!(this , __index) .write(   (18446744073709551615 as usize ) as u8   ) ;
  { <std_shared_ptr_Closure_ as Destructible>::destroy ( LvalueRef::bind((  { __cpp2rust_alternative_87 ( LvalueRef ::bind ( field_ptr!(this , __all) ) , ) }   ).as_pointer() ) , ) }   ;
} else {   { std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__destroy_7_4 ( LvalueRef::bind(this.clone()) , ) }   ;
} } } pub fn __destroy_7_4 ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { } } }
impl Destructible for std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_variant_storage_false__std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
} }
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {}
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {}
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {}
impl std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__ {}
pub fn holds_alternative_161(
    v: LvalueRef<
        Const<std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let v = v.const_cast();
    const _: () = assert!(true, "__cpp2rust_count<T, Ts...> == 1");;
    return {
        {
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index ( LvalueRef::bind((v ).clone()) , )
        }
    } == { { __cpp2rust_index_among_99() } };
}
pub fn get_162(
    v: LvalueRef<
        Const<std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<std_monostate>> {
    let v = v.const_cast();
    if ({
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index(
            LvalueRef::bind((v).clone()),
        )
    }) != (0_u64 as usize)
    {
        {
            throwing___throw_bad_variant_access_163()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_88(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_164(
    v: LvalueRef<
        Const<std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<std_shared_ptr_Closure_>> {
    let v = v.const_cast();
    if ({
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index(
            LvalueRef::bind((v).clone()),
        )
    }) != (3_u64 as usize)
    {
        {
            throwing___throw_bad_variant_access_163()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_91(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_165(
    v: LvalueRef<
        Const<std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<Vec<i8>>> {
    let v = v.const_cast();
    if ({
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index(
            LvalueRef::bind((v).clone()),
        )
    }) != (2_u64 as usize)
    {
        {
            throwing___throw_bad_variant_access_163()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_90(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_166(
    v: LvalueRef<
        Const<std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) -> LvalueRef<Const<f64>> {
    let v = v.const_cast();
    if ({
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index(
            LvalueRef::bind((v).clone()),
        )
    }) != (1_u64 as usize)
    {
        {
            throwing___throw_bad_variant_access_163()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_89(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_if_167(
    mut v: Ptr<std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__>,
) -> Ptr<std_shared_ptr_Closure_> {
    return if (!((v).is_null()))
        && (({
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index ( LvalueRef::bind((v ).clone()) , )
        }) == (3_u64 as usize))
    {
        ({ __cpp2rust_alternative_87(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer()
    } else {
        Ptr::<std_shared_ptr_Closure_>::null()
    };
}
pub fn get_if_168(
    mut v: Ptr<std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__>,
) -> Ptr<f64> {
    return if (!((v).is_null()))
        && (({
            std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index ( LvalueRef::bind((v ).clone()) , )
        }) == (1_u64 as usize))
    {
        ({ __cpp2rust_alternative_89(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast()
    } else {
        Ptr::<f64>::null()
    };
}
pub fn get_if_169(
    mut v: Ptr<std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__>,
) -> Ptr<std_shared_ptr_Closure_> {
    return { get_if_167(v) };
}
pub fn get_if_170(
    mut v: Ptr<std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__>,
) -> Ptr<f64> {
    return { get_if_168(v) };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_void__1_ {}
impl std___cpp2rust_visitor_void__1_ {
    pub fn visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let f = f.as_pointer();
        let v = v.const_cast();
        {
            std___cpp2rust_visitor_void__1_::visit_from_2_0_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
        };
        return;
    }
    pub fn visit_from_2_0_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let f = f.as_pointer();
        let v = v.const_cast();
        {
            if ({
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index ( LvalueRef::bind((v ).clone()) , )
            }) != (0_u64 as usize)
            {
                {
                    std___cpp2rust_visitor_void__1_::visit_from_2_1_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_struct_std_monostate_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_162 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).const_cast() ) , )
        });
        return;
    }
    pub fn visit_from_2_1_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let f = f.as_pointer();
        let v = v.const_cast();
        {
            if ({
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index ( LvalueRef::bind((v ).clone()) , )
            }) != (1_u64 as usize)
            {
                {
                    std___cpp2rust_visitor_void__1_::visit_from_2_2_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_double_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_166 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).const_cast() ) , )
        });
        return;
    }
    pub fn visit_from_2_2_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let f = f.as_pointer();
        let v = v.const_cast();
        {
            if ({
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::index ( LvalueRef::bind((v ).clone()) , )
            }) != (2_u64 as usize)
            {
                {
                    std___cpp2rust_visitor_void__1_::visit_from_2_3_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_basic_string_char__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_165 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).const_cast() ) , )
        });
        return;
    }
    pub fn visit_from_2_3_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<
            Const<
                std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
            >,
        >,
    ) {
        let f = f.as_pointer();
        let v = v.const_cast();
        {}
        ({
            std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_shared_ptr_struct_Closure__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_164 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).const_cast() ) , )
        });
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_void__0_ {}
impl std___cpp2rust_visitor_void__0_ {
    pub fn visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_shared_ptr_struct_Closure__ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<std_shared_ptr_Closure_>>,
    ) {
        let f = f.as_pointer();
        let args = args.const_cast();
        {
            {
                __invoke_5(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
    pub fn visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_basic_string_char__ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<Vec<i8>>>,
    ) {
        let f = f.as_pointer();
        let args = args.const_cast();
        {
            {
                __invoke_6(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
    pub fn visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_double_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<f64>>,
    ) {
        let f = f.as_pointer();
        let args = args.const_cast();
        {
            {
                __invoke_7(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
    pub fn visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_struct_std_monostate_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<std_monostate>>,
    ) {
        let f = f.as_pointer();
        let args = args.const_cast();
        {
            {
                __invoke_4(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
}
pub fn visit_171(
    f: RvalueRef<FnPtr<Generic>>,
    variants: LvalueRef<
        Const<std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__>,
    >,
) {
    let f = f.as_pointer();
    let variants = variants.const_cast();
    if ({
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::valueless_by_exception ( LvalueRef::bind((variants ).clone()) , )
    }) || (false)
    {
        {
            throwing___throw_bad_variant_access_163()
        };
    }
    ({
        std___cpp2rust_visitor_void__1_::visit_1_class__lambda_at_script_interpreter_cpp_38_9__const_class_std_variant_struct_std_monostate__double__class_std_basic_string_char___class_std_shared_ptr_struct_Closure____ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (variants ).clone() ) , )
    });
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct Closure {
    #[offset(0)]
    #[byte_size(8)]
    pub body: Ptr<Node>,
    #[offset(8)]
    #[byte_size(24)]
    pub params: CxxVector<Vec<i8>>,
    #[offset(32)]
    #[byte_size(16)]
    pub env: std_shared_ptr_Env_,
}
impl Closure {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Closure>>) {
        let _a0 = _a0.const_cast();
        field!(this, body).write(field!(_a0, body).cloned());
        CxxVector::construct(
            field_ptr!(this, params),
            ((field_ptr!(_a0, params)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, params)));
            }
        });
        std_shared_ptr_Env_::constructor_9(
            field_ptr!(this, env),
            LvalueRef::bind(field_ptr!(_a0, env)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, env)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Closure>) {
        let _a0 = _a0.as_pointer();
        field!(this, body).write({ (*_a0.upgrade().deref()).body.clone() });
        CxxVector::construct(
            field_ptr!(this, params),
            ((field_ptr!(_a0, params)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, params)));
            }
        });
        std_shared_ptr_Env_::constructor_11(
            field_ptr!(this, env),
            RvalueRef::bind(field_ptr!(_a0, env)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, env)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, body).write(Ptr::<Node>::null());
        CxxVector::construct(field_ptr!(this, params), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, params)));
            }
        });
        field!(this, env).write(<std_shared_ptr_Env_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, env)));
            }
        });
    }
}
pub fn operator_shl_172(o: LvalueRef<Stream>, x: LvalueRef<Const<Value_>>) -> LvalueRef<Stream> {
    let o = o.as_pointer();
    let x = x.const_cast();
    {
        temporary!(__tmp_27: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_27 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {
                        let o: Ptr<Stream> = (o).clone();
                    },
                    |a: LvalueRef<Const<std_monostate>>| {
                        let a = a.const_cast();
                        {
                            {
                                o.with_mut(|__v: &mut Stream| {
                                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"nil")))
                                });
                            };
                        }
                    },
                    |a: LvalueRef<Const<std_shared_ptr_Closure_>>| {
                        let a = a.const_cast();
                        {
                            {
                                match (
                                    {
                                        o.with_mut(|__v: &mut Stream| {
                                            __v.put_c_string(
                                                &(Ptr::<i8>::from_string_literal(b"fn/")),
                                            )
                                        });
                                        (o).clone()
                                    },
                                    {
                                        (((*({
                                            std_shared_ptr_Closure_::operator_arrow(
                                                LvalueRef::bind((a).clone()),
                                            )
                                        })
                                        .upgrade()
                                        .deref())
                                        .params)
                                            .size()) as u64
                                    },
                                ) {
                                    (__tmp_28, mut __tmp_29) => {
                                        __tmp_28.with_mut(|__v: &mut Stream| __v.put(__tmp_29));
                                    }
                                };
                            }
                        }
                    },
                    |a: LvalueRef<Const<Vec<i8>>>| {
                        let a = a.const_cast();
                        {
                            {
                                {
                                    let mut __tmp_30 = { (*a.upgrade().deref()).clone() };
                                    o.with_mut(|__v: &mut Stream| {
                                        __v.put_str(&string_bytes(&__tmp_30))
                                    });
                                };
                            }
                        }
                    },
                    |a: LvalueRef<Const<f64>>| {
                        let a = a.const_cast();
                        {
                            {
                                {
                                    let mut __tmp_31 = { a.read() };
                                    o.with_mut(|__v: &mut Stream| __v.put(__tmp_31));
                                };
                            }
                        }
                    }
                )))
            );
            visit_171(
                RvalueRef::bind(__tmp_27.as_pointer()),
                LvalueRef::bind(field_ptr!(x, v)),
            )
        }
    };
    return LvalueRef::bind((o).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Value_ {
    #[offset(0)]
    #[byte_size(40)]
    pub v: std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__,
}
impl Value_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::construct_1(field_ptr!(this, v)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, d: f64) {
        let d: Value<f64> = Rc::new(RefCell::new(d));
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_4_2(field_ptr!(this, v), LvalueRef::bind(d .as_pointer() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, s: ParameterObject<Vec<i8>>) {
        let s = s.as_pointer();
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_4_3(field_ptr!(this, v), RvalueRef::bind((s ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, c: ParameterObject<std_shared_ptr_Closure_>) {
        let c = c.as_pointer();
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_4_4(field_ptr!(this, v), RvalueRef::bind((c ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
    pub fn truthy(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (!({ holds_alternative_161(LvalueRef::bind(field_ptr!(this, v))) }))
            && (!((!({ get_if_170(field_ptr!(this, v)) }).is_null())
                && ((({ get_if_170(field_ptr!(this, v)) }).read()) == 0_f64)));
    }
    pub fn constructor_6(this: Ptr<Self>, _a0: LvalueRef<Const<Value_>>) {
        let _a0 = _a0.const_cast();
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_2(field_ptr!(this, v), LvalueRef::bind(field_ptr!(_a0 , v) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
    pub fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<Value_>) {
        let _a0 = _a0.as_pointer();
        std_variant_std_monostate__double__std_basic_string_char___std_shared_ptr_Closure__::constructor_3(field_ptr!(this, v), RvalueRef::bind(field_ptr!(_a0 , v) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct Env { #[offset(0)] #[byte_size(16)] pub __base : std_enable_shared_from_this_Env_ , #[offset(16)] #[byte_size(24)] pub vars : std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___ , #[offset(40)] #[byte_size(16)] pub up : std_shared_ptr_Env_ , }
impl Env {
    pub fn constructor_1(this: Ptr<Self>, u: ParameterObject<std_shared_ptr_Env_>) {
        let u = u.as_pointer();
        field!(this, __base).write(<std_enable_shared_from_this_Env_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___::constructor_1(field_ptr!(this, vars)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, vars)));
            }
        });
        std_shared_ptr_Env_::constructor_11(field_ptr!(this, up), RvalueRef::bind((u).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, up)));
            }
        });
    }
    pub fn at(
        this: LvalueRef<Self>,
        n: std_basic_string_view_char__std_char_traits_char__,
    ) -> LvalueRef<Value_> {
        let this = this.as_pointer();
        let n: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(n));
        {
            let mut e: Ptr<Env> = (this).clone();
            'loop_: while !(e).is_null() {
                'for_body: {
                    {
                        let it : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::find_66_class_std_basic_string_view_char__struct_std_less_void__struct_std___is_transparent ( LvalueRef::bind(field_ptr!(field_ptr!(e , vars) , __base) ) , LvalueRef ::bind ( n .as_pointer() ) , ) }   )) ;
                        if {
                            temporary!(__tmp_32: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                temporary!(
                                    __tmp_32 = Rc::new(RefCell::new({
                                        std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::end_21 ( LvalueRef::bind(field_ptr!(field_ptr!(e , vars) , __base) ) , )
                                    }))
                                );
                                operator_ne_35(
                                    LvalueRef::bind(it.as_pointer()),
                                    LvalueRef::bind(__tmp_32.as_pointer()),
                                )
                            }
                        } {
                            return LvalueRef ::bind ( (  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref()   ).1 .as_pointer() ) ;
                        }
                    }
                }
                e = { std_shared_ptr_Env_::get(LvalueRef::bind(field_ptr!(e, up))) };
            }
        }
        {
            temporary!(__tmp_35: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_34: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_33: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                    std_runtime_error::constructor_1(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_33 = Rc::new(RefCell::new({
                                let mut __s =
                                    (Ptr::<i8>::from_string_literal(b"undefined ")).to_c_bytes();
                                __s.extend_from_slice(
                                    &(*temporary!(__tmp_34, {
                                        temporary!(
                                            __tmp_35 =
                                                Rc::new(RefCell::new(CxxAllocator::zero_init()))
                                        );
                                        basic_string_construct_173(
                                            __tmp_34.as_pointer(),
                                            LvalueRef::bind(n.as_pointer()),
                                            LvalueRef::bind(__tmp_35.as_pointer()),
                                        )
                                    })
                                    .upgrade()
                                    .deref()),
                                );
                                __s
                            }))
                        )),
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
            )
        };
        panic!("ub: non-void function does not return a value")
    }
    pub fn child(this: LvalueRef<Self>, __return: Ptr<std_shared_ptr_Env_>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_36: Value<std_shared_ptr_Env_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_36, {
                    std_enable_shared_from_this_Env_::shared_from_this_1(
                        LvalueRef::bind(field_ptr!(this, __base)),
                        __tmp_36.as_pointer(),
                    )
                });
                make_shared_43(__return.clone(), RvalueRef::bind(__tmp_36.as_pointer()))
            }
        };
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Env>>) {
        let _a0 = _a0.const_cast();
        std_enable_shared_from_this_Env_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___::constructor_3(field_ptr!(this, vars), LvalueRef::bind(field_ptr!(_a0 , vars) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, vars)));
            }
        });
        std_shared_ptr_Env_::constructor_9(
            field_ptr!(this, up),
            LvalueRef::bind(field_ptr!(_a0, up)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, up)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Env>) {
        let _a0 = _a0.as_pointer();
        std_enable_shared_from_this_Env_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___::constructor_4(field_ptr!(this, vars), RvalueRef::bind(field_ptr!(_a0 , vars) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, vars)));
            }
        });
        std_shared_ptr_Env_::constructor_11(
            field_ptr!(this, up),
            RvalueRef::bind(field_ptr!(_a0, up)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, up)));
            }
        });
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Node {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Node_VTable>,
}
pub struct Node_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Node>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Node>),
    pub __destroy: fn(Ptr<Node>),
    pub eval: fn(LvalueRef<Const<Node>>, Ptr<Value_>, LvalueRef<Env>),
}
impl Node {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Node>(c"4Node"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        eval: |__this, __a0, __a1| pure_virtual_call(),
    };
    pub fn eval_virtual(this: LvalueRef<Const<Node>>, __a0: Ptr<Value_>, __a1: LvalueRef<Env>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().eval;
        __f(this, __a0, __a1)
    }
}
impl Node {
    fn delete_virtual(__p: Ptr<Node>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Node {
    fn destroy_virtual(this: LvalueRef<Node>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Node {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Node>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Node::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Num {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Node,
    #[offset(8)]
    pub d: f64,
}
impl Num {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Num>(c"3Num"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Num>(offset_of_field!(Num, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Num>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Num>(offset_of_field!(Num, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Num>(offset_of_field!(Num, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        eval: |__this, __a0, __a1| {
            Num::eval(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<Num>(offset_of_field!(Num, __base)),
                ),
                __a0,
                __a1,
            )
        },
    };
    pub fn eval_virtual(this: LvalueRef<Const<Num>>, __a0: Ptr<Value_>, __a1: LvalueRef<Env>) {
        Node::eval_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl Num {
    fn delete_virtual(__p: Ptr<Num>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Num {
    fn destroy_virtual(this: LvalueRef<Num>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Num {
    pub fn constructor_1(this: Ptr<Self>, mut d: f64) {
        Node::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Num::__VTABLE_0));
        field!(this, d).write(d);
    }
    pub fn eval(this: LvalueRef<Const<Self>>, __return: Ptr<Value_>, _a0: LvalueRef<Env>) {
        let this = this.const_cast();
        let _a0 = _a0.as_pointer();
        Value_::constructor_2(__return.clone(), field!(this, d).read());
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Num>>) {
        let _a0 = _a0.const_cast();
        Node::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Num::__VTABLE_0));
        field!(this, d).write(field!(_a0, d).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Num>) {
        let _a0 = _a0.as_pointer();
        Node::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Num::__VTABLE_0));
        field!(this, d).write({ (*_a0.upgrade().deref()).d });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Str {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Node,
    #[offset(8)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl Str {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Str>(c"3Str"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Str>(offset_of_field!(Str, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Str>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Str>(offset_of_field!(Str, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Str>(offset_of_field!(Str, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        eval: |__this, __a0, __a1| {
            Str::eval(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<Str>(offset_of_field!(Str, __base)),
                ),
                __a0,
                __a1,
            )
        },
    };
    pub fn eval_virtual(this: LvalueRef<Const<Str>>, __a0: Ptr<Value_>, __a1: LvalueRef<Env>) {
        Node::eval_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl Str {
    fn delete_virtual(__p: Ptr<Str>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Str {
    fn destroy_virtual(this: LvalueRef<Str>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Str {
    pub fn constructor_1(this: Ptr<Self>, s: ParameterObject<Vec<i8>>) {
        let s = s.as_pointer();
        Node::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Str::__VTABLE_0));
        field!(this, s).write(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
    pub fn eval(this: LvalueRef<Const<Self>>, __return: Ptr<Value_>, _a0: LvalueRef<Env>) {
        let this = this.const_cast();
        let _a0 = _a0.as_pointer();
        {
            temporary!(__tmp_37: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Value_::constructor_3(
                __return.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_37 = Rc::new(RefCell::new(((*this.upgrade().deref()).s).clone()))
                )),
            )
        };
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Str>>) {
        let _a0 = _a0.const_cast();
        Node::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Str::__VTABLE_0));
        field!(this, s).write(((*_a0.upgrade().deref()).s).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Str>) {
        let _a0 = _a0.as_pointer();
        Node::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Str::__VTABLE_0));
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Var {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Node,
    #[offset(8)]
    #[byte_size(32)]
    pub n: Vec<i8>,
}
impl Var {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<Var>(c"3Var"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Var>(offset_of_field!(Var, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Var>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Var>(offset_of_field!(Var, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Var>(offset_of_field!(Var, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        eval: |__this, __a0, __a1| {
            Var::eval(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<Var>(offset_of_field!(Var, __base)),
                ),
                __a0,
                __a1,
            )
        },
    };
    pub fn eval_virtual(this: LvalueRef<Const<Var>>, __a0: Ptr<Value_>, __a1: LvalueRef<Env>) {
        Node::eval_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl Var {
    fn delete_virtual(__p: Ptr<Var>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Var {
    fn destroy_virtual(this: LvalueRef<Var>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Var {
    pub fn constructor_1(this: Ptr<Self>, n: ParameterObject<Vec<i8>>) {
        let n = n.as_pointer();
        Node::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Var::__VTABLE_0));
        field!(this, n).write(n.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
            }
        });
    }
    pub fn eval(this: LvalueRef<Const<Self>>, __return: Ptr<Value_>, e: LvalueRef<Env>) {
        let this = this.const_cast();
        let e = e.as_pointer();
        Value_::constructor_6(
            __return.clone(),
            LvalueRef::bind(
                ({
                    Env::at(LvalueRef::bind((e).clone()), {
                        basic_string_convert_26(LvalueRef::bind(field_ref!(this, n).as_pointer()))
                    })
                })
                .as_pointer(),
            ),
        );
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Var>>) {
        let _a0 = _a0.const_cast();
        Node::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Var::__VTABLE_0));
        field!(this, n).write(((*_a0.upgrade().deref()).n).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Var>) {
        let _a0 = _a0.as_pointer();
        Node::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Var::__VTABLE_0));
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
pub struct List {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Node,
    #[offset(8)]
    #[byte_size(24)]
    pub c: CxxVector<std_unique_ptr_Node__std_default_delete_Node__>,
}
impl List {
    const __VTABLE_0: Node_VTable = Node_VTable {
        __type: TypeInfo::of::<List>(c"4List"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<List>(offset_of_field!(List, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<List>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<List>(offset_of_field!(List, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<List>(offset_of_field!(List, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        eval: |__this, __a0, __a1| {
            List::eval(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<List>(offset_of_field!(List, __base)),
                ),
                __a0,
                __a1,
            )
        },
    };
    pub fn eval_virtual(this: LvalueRef<Const<List>>, __a0: Ptr<Value_>, __a1: LvalueRef<Env>) {
        Node::eval_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl List {
    fn delete_virtual(__p: Ptr<List>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl List {
    fn destroy_virtual(this: LvalueRef<List>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl List {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<List>) {
        let _a0 = _a0.as_pointer();
        Node::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&List::__VTABLE_0));
        CxxVector::construct(field_ptr!(this, c), ((field_ptr!(_a0, c)).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Node::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&List::__VTABLE_0));
        CxxVector::construct(field_ptr!(this, c), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Parser {
    #[offset(0)]
    #[byte_size(16)]
    pub s: std_basic_string_view_char__std_char_traits_char__,
}
impl Parser {
    pub fn ws(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while (!({
            std_basic_string_view_char__std_char_traits_char__::empty(LvalueRef::bind(field_ptr!(
                this, s
            )))
        })) && ((((({
            std_basic_string_view_char__std_char_traits_char__::operator_index(
                LvalueRef::bind(field_ptr!(this, s)),
                0_usize,
            )
        })
        .const_cast()
        .read()) as i32)
            == ((' ' as i8) as i32))
            || (((({
                std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(field_ptr!(this, s)),
                    0_usize,
                )
            })
            .const_cast()
            .read()) as i32)
                == (('\n' as i8) as i32)))
        {
            {
                std_basic_string_view_char__std_char_traits_char__::remove_prefix(
                    LvalueRef::bind(field_ptr!(this, s)),
                    1_usize,
                )
            };
        }
    }
    pub fn parse(
        this: LvalueRef<Self>,
        __return: Ptr<std_unique_ptr_Node__std_default_delete_Node__>,
    ) {
        let this = this.as_pointer();
        {
            Parser::ws(LvalueRef::bind(this.clone()))
        };
        if {
            std_basic_string_view_char__std_char_traits_char__::empty(LvalueRef::bind(field_ptr!(
                this, s
            )))
        } {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                    std_runtime_error::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"eof"),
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
        if ((({
            std_basic_string_view_char__std_char_traits_char__::operator_index(
                LvalueRef::bind(field_ptr!(this, s)),
                0_usize,
            )
        })
        .const_cast()
        .read()) as i32)
            == (('(' as i8) as i32)
        {
            {
                std_basic_string_view_char__std_char_traits_char__::remove_prefix(
                    LvalueRef::bind(field_ptr!(this, s)),
                    1_usize,
                )
            };
            object!(l, std_unique_ptr_List__std_default_delete_List__, |l| ({
                make_unique_38(l.clone())
            }));
            {
                Parser::ws(LvalueRef::bind(this.clone()))
            };
            'loop_: while (!({
                std_basic_string_view_char__std_char_traits_char__::empty(LvalueRef::bind(
                    field_ptr!(this, s),
                ))
            })) && (((({
                std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(field_ptr!(this, s)),
                    0_usize,
                )
            })
            .const_cast()
            .read()) as i32)
                != ((')' as i8) as i32))
            {
                'for_body: {
                    {
                        temporary!(__tmp_38: Value<std_unique_ptr_Node__std_default_delete_Node__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        CxxVector::push_back(
                            (field_ptr!(
                                {
                                    std_unique_ptr_List__std_default_delete_List__::operator_arrow(
                                        LvalueRef::bind(l.as_pointer()),
                                    )
                                },
                                c
                            ))
                            .bind_lvalue(),
                            (temporary!(__tmp_38, {
                                Parser::parse(LvalueRef::bind(this.clone()), __tmp_38.as_pointer())
                            }))
                            .bind_rvalue(),
                        )
                    };
                }
                ({ Parser::ws(LvalueRef::bind(this.clone())) });
            }
            if {
                std_basic_string_view_char__std_char_traits_char__::empty(LvalueRef::bind(
                    field_ptr!(this, s),
                ))
            } {
                ::libcc2rs::throw(
                    {
                        let __p =
                            Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                        std_runtime_error::constructor_2(
                            __p.clone(),
                            Ptr::<i8>::from_string_literal(b"unclosed"),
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
            ({
                std_basic_string_view_char__std_char_traits_char__::remove_prefix(
                    LvalueRef::bind(field_ptr!(this, s)),
                    1_usize,
                )
            });
            std_unique_ptr_Node__std_default_delete_Node__::constructor_7_1(
                __return.clone(),
                RvalueRef::bind(l.as_pointer()),
            );
            return;
        }
        if ((({
            std_basic_string_view_char__std_char_traits_char__::operator_index(
                LvalueRef::bind(field_ptr!(this, s)),
                0_usize,
            )
        })
        .const_cast()
        .read()) as i32)
            == (('\"' as i8) as i32)
        {
            let mut e: usize = {
                std_basic_string_view_char__std_char_traits_char__::find_44(
                    LvalueRef::bind(field_ptr!(this, s)),
                    '\"' as i8,
                    1_usize,
                )
            };
            object!(r, std_unique_ptr_Str__std_default_delete_Str__, |r| {
                temporary!(__tmp_40: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_41: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_39: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_39, {
                        temporary!(
                            __tmp_40 = Rc::new(RefCell::new({
                                std_basic_string_view_char__std_char_traits_char__::substr(
                                    LvalueRef::bind(field_ptr!(this, s)),
                                    1_usize,
                                    (e).wrapping_sub(1_usize),
                                )
                            }))
                        );
                        temporary!(__tmp_41 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                        basic_string_construct_173(
                            __tmp_39.as_pointer(),
                            LvalueRef::bind(__tmp_40.as_pointer()),
                            LvalueRef::bind(__tmp_41.as_pointer()),
                        )
                    });
                    make_unique_39(r.clone(), RvalueRef::bind(__tmp_39.as_pointer()))
                }
            });
            {
                std_basic_string_view_char__std_char_traits_char__::remove_prefix(
                    LvalueRef::bind(field_ptr!(this, s)),
                    (e).wrapping_add(1_usize),
                )
            };
            std_unique_ptr_Node__std_default_delete_Node__::constructor_7_2(
                __return.clone(),
                RvalueRef::bind(r.as_pointer()),
            );
            return;
        }
        let mut e: usize = {
            std_basic_string_view_char__std_char_traits_char__::find_first_of_54(
                LvalueRef::bind(field_ptr!(this, s)),
                Ptr::<i8>::from_string_literal(b" ()\n"),
                0_usize,
            )
        };
        object!(t, Vec<i8>, |t| {
            temporary!(__tmp_42: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_43: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_42 = Rc::new(RefCell::new({
                        std_basic_string_view_char__std_char_traits_char__::substr(
                            LvalueRef::bind(field_ptr!(this, s)),
                            0_usize,
                            e,
                        )
                    }))
                );
                temporary!(__tmp_43 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_173(
                    t.clone(),
                    LvalueRef::bind(__tmp_42.as_pointer()),
                    LvalueRef::bind(__tmp_43.as_pointer()),
                )
            }
        });
        {
            std_basic_string_view_char__std_char_traits_char__::remove_prefix(
                LvalueRef::bind(field_ptr!(this, s)),
                { (*t.borrow()).len() - 1 },
            )
        };
        let end: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
        let d: Value<f64> = Rc::new(RefCell::new(libcc2rs::c_strtod(
            t.decay(),
            end.as_pointer(),
        )));
        if (((*end.borrow()).read()) as i32) == 0 {
            {
                temporary!(__tmp_44: Value<std_unique_ptr_Num__std_default_delete_Num__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_unique_ptr_Node__std_default_delete_Node__::constructor_7_3(
                    __return.clone(),
                    RvalueRef::bind(temporary!(__tmp_44, {
                        make_unique_40(__tmp_44.as_pointer(), LvalueRef::bind(d.as_pointer()))
                    })),
                )
            };
            return;
        }
        {
            temporary!(__tmp_45: Value<std_unique_ptr_Var__std_default_delete_Var__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_unique_ptr_Node__std_default_delete_Node__::constructor_7_4(
                __return.clone(),
                RvalueRef::bind(temporary!(__tmp_45, {
                    make_unique_41(__tmp_45.as_pointer(), RvalueRef::bind(t.as_pointer()))
                })),
            )
        };
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Parser {
    fn default() -> Self {
        {
            Parser {
                s: <std_basic_string_view_char__std_char_traits_char__>::default(),
            }
        }
    }
}
pub fn num_174(v: LvalueRef<Const<Value_>>) -> f64 {
    let v = v.const_cast();
    {
        let mut d: Ptr<f64> = { get_if_170(field_ptr!(v, v)) };
        if !(d).is_null() {
            return d.read();
        }
    }
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
            std_runtime_error::constructor_2(
                __p.clone(),
                Ptr::<i8>::from_string_literal(b"not a number"),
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
    panic!("ub: non-void function does not return a value")
}
impl List {
    pub fn eval(this: LvalueRef<Const<Self>>, __return: Ptr<Value_>, e: LvalueRef<Env>) {
        let this = this.const_cast();
        let e = e.as_pointer();
        if ((*this.upgrade().deref()).c).empty() {
            Value_::constructor_1(__return.clone());
            return;
        }
        {
            let mut v: Ptr<Var> = {
                let __p = {
                    std_unique_ptr_Node__std_default_delete_Node__::get(LvalueRef::bind({
                        ((*this.upgrade().deref()).c).element(0_usize)
                    }))
                };
                if __p.is_null() {
                    Ptr::<Var>::null()
                } else {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__cast;
                    __f(__p.clone(), ::std::any::TypeId::of::<Var>())
                        .map_or(Ptr::<Var>::null(), |__r| *__r.downcast().unwrap())
                }
            };
            if !(v).is_null() {
                let n: Ptr<Vec<i8>> = field_ref!(v, n).as_pointer();
                if (Ptr::<i8>::from_string_literal(b"def")).with_c_str(|__s| {
                    (*n.upgrade().deref())[..(*n.upgrade().deref()).len().saturating_sub(1)] == *__s
                }) {
                    {
                        temporary!(__tmp_46: Value<Value_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        Value_::constructor_6(__return.clone(), LvalueRef::bind((  { temporary!(__tmp_46,   { Node::eval_virtual ( LvalueRef::bind(  { std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind((  { throwing_vector_at_175 ( LvalueRef ::bind ( field_ptr!(this , c) ) , 2_usize , ) }   ).const_cast() ) , ) }   ) , __tmp_46.as_pointer() , LvalueRef ::bind ( (e ).clone() ) , ) }   ); assign!(*(  { std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___ :: operator_index_4 ( LvalueRef::bind(field_ptr!(e , vars) ) , LvalueRef ::bind ( field_ref!((  { dynamic_cast_or_throw_176 ( LvalueRef ::bind ( (  { std_unique_ptr_Node__std_default_delete_Node__ :: operator_deref ( LvalueRef::bind((  { throwing_vector_at_175 ( LvalueRef ::bind ( field_ptr!(this , c) ) , 1_usize , ) }   ).const_cast() ) , ) }   ).as_pointer() ) , ) }   ).const_cast() , n).as_pointer() ) , ) }   ).as_pointer()  = RvalueRef(__tmp_46)) }   ).as_pointer() ))
                    };
                    return;
                }
                if (Ptr::<i8>::from_string_literal(b"if")).with_c_str(|__s| {
                    (*n.upgrade().deref())[..(*n.upgrade().deref()).len().saturating_sub(1)] == *__s
                }) {
                    if {
                        temporary!(__tmp_47: Value<Value_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            Value_::truthy(LvalueRef::bind(temporary!(__tmp_47, {
                                Node::eval_virtual(
                                    LvalueRef::bind({
                                        std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind((  { throwing_vector_at_175 ( LvalueRef ::bind ( field_ptr!(this , c) ) , 1_usize , ) }   ).const_cast() ) , )
                                    }),
                                    __tmp_47.as_pointer(),
                                    LvalueRef::bind((e).clone()),
                                )
                            })))
                        }
                    } {
                        {
                            Node::eval_virtual(
                                LvalueRef::bind({
                                    std_unique_ptr_Node__std_default_delete_Node__::operator_arrow(
                                        LvalueRef::bind(
                                            ({
                                                throwing_vector_at_175(
                                                    LvalueRef::bind(field_ptr!(this, c)),
                                                    2_usize,
                                                )
                                            })
                                            .const_cast(),
                                        ),
                                    )
                                }),
                                __return.clone(),
                                LvalueRef::bind((e).clone()),
                            )
                        };
                    } else {
                        if ((*this.upgrade().deref()).c).size() > 3_usize {
                            {
                                Node::eval_virtual(
                                    LvalueRef::bind({
                                        std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind( { ((*this .upgrade().deref()) . c ).element( 3_usize  ) }  ) , )
                                    }),
                                    __return.clone(),
                                    LvalueRef::bind((e).clone()),
                                )
                            };
                        } else {
                            Value_::constructor_1(__return.clone());
                        };
                    };
                    return;
                }
                if (Ptr::<i8>::from_string_literal(b"fn")).with_c_str(|__s| {
                    (*n.upgrade().deref())[..(*n.upgrade().deref()).len().saturating_sub(1)] == *__s
                }) {
                    object!(cl, std_shared_ptr_Closure_, |cl| ({
                        make_shared_44(cl.clone())
                    }));
                    {
                        let __range3: Ptr<
                            CxxVector<std_unique_ptr_Node__std_default_delete_Node__>,
                        > = field_ptr!(
                            (({
                                std_unique_ptr_Node__std_default_delete_Node__::operator_deref(
                                    LvalueRef::bind(
                                        ({
                                            throwing_vector_at_175(
                                                LvalueRef::bind(field_ptr!(this, c)),
                                                1_usize,
                                            )
                                        })
                                        .const_cast(),
                                    ),
                                )
                            })
                            .as_pointer())
                            .derived_ptr::<List>(offset_of_field!(List, __base)),
                            c
                        );
                        let __begin3: Value<
                            RandomAccessIterator<std_unique_ptr_Node__std_default_delete_Node__>,
                        > = Rc::new(RefCell::new((*__range3.upgrade().deref()).begin()));
                        let __end3: Value<
                            RandomAccessIterator<std_unique_ptr_Node__std_default_delete_Node__>,
                        > = Rc::new(RefCell::new((*__range3.upgrade().deref()).end()));
                        'loop_: for _ in Iterator::new(
                            (__begin3.as_pointer()).bind_lvalue(),
                            (__end3.as_pointer()).bind_lvalue_const(),
                        ) {
                            let p: Ptr<std_unique_ptr_Node__std_default_delete_Node__> =
                                (Indirection::indirection(
                                    (__begin3.as_pointer()).bind_lvalue_const(),
                                ))
                                .const_cast();
                            CxxVector::push_back((field_ptr!(  { std_shared_ptr_Closure_ :: operator_arrow ( LvalueRef::bind(cl .as_pointer() ) , ) }   , params) ).bind_lvalue(), (field_ref!((  { dynamic_cast_or_throw_176 ( LvalueRef ::bind ( (  { std_unique_ptr_Node__std_default_delete_Node__ :: operator_deref ( LvalueRef::bind((p ).clone()) , ) }   ).as_pointer() ) , ) }   ).const_cast() , n).as_pointer() ).bind_lvalue_const()) ;
                        }
                    }
                    let __rhs = {
                        std_unique_ptr_Node__std_default_delete_Node__::get(LvalueRef::bind(
                            ({
                                throwing_vector_at_175(
                                    LvalueRef::bind(field_ptr!(this, c)),
                                    2_usize,
                                )
                            })
                            .const_cast(),
                        ))
                    };
                    field!(
                        {
                            std_shared_ptr_Closure_::operator_arrow(LvalueRef::bind(
                                cl.as_pointer(),
                            ))
                        },
                        body
                    )
                    .write(__rhs);
                    {
                        temporary!(__tmp_48: Value<std_shared_ptr_Env_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(__tmp_48, {
                                std_enable_shared_from_this_Env_::shared_from_this_1(
                                    LvalueRef::bind(field_ptr!(e, __base)),
                                    __tmp_48.as_pointer(),
                                )
                            });
                            assign!(
                                *field_ptr!(
                                    {
                                        std_shared_ptr_Closure_::operator_arrow(LvalueRef::bind(
                                            cl.as_pointer(),
                                        ))
                                    },
                                    env
                                ) = RvalueRef(__tmp_48)
                            )
                        }
                    };
                    {
                        temporary!(__tmp_49: Value<std_shared_ptr_Closure_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        Value_::constructor_4(
                            __return.clone(),
                            ParameterObject::bind(temporary!(
                                __tmp_49,
                                std_shared_ptr_Closure_::constructor_11(
                                    __tmp_49.as_pointer(),
                                    RvalueRef::bind(cl.as_pointer())
                                )
                            )),
                        )
                    };
                    return;
                }
                if (Ptr::<i8>::from_string_literal(b"do")).with_c_str(|__s| {
                    (*n.upgrade().deref())[..(*n.upgrade().deref()).len().saturating_sub(1)] == *__s
                }) {
                    let r: Ptr<Value_> = __return.clone();
                    Value_::constructor_1(__return.clone());
                    let _returned_r = ::libcc2rs::ReturnGuard::new({
                        let __object = __return.clone();
                        move || {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(
                                __object.offset(0),
                            ));
                        }
                    });
                    {
                        let mut i: usize = 1_usize;
                        'loop_: while i < ((*this.upgrade().deref()).c).size() {
                            'for_body: {
                                {
                                    temporary!(__tmp_50: Value<Value_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                    {
                                        temporary!(__tmp_50, {
                                            Node::eval_virtual(
                                                LvalueRef::bind({
                                                    std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind( { ((*this .upgrade().deref()) . c ).element( i  ) }  ) , )
                                                }),
                                                __tmp_50.as_pointer(),
                                                LvalueRef::bind((e).clone()),
                                            )
                                        });
                                        assign!(r = RvalueRef(__tmp_50))
                                    }
                                };
                            }
                            i.prefix_inc();
                        }
                    }
                    _returned_r.release();
                    return;
                }
                ops_177_guard.init(||  { let __static: Value<std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ > = { let __v: Value<std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); { temporary!(__tmp_52: Value<Box<[ (Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_51: Value<CxxInitializerList<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____::constructor_11(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_51 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_52 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new( {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"+" ) ).to_c_bytes(); __bytes.push(0); __bytes}  )), Rc::new(RefCell::new( FnPtr::<fn(f64 ,f64 ,) -> f64 >::new ( | mut a : f64 , mut b : f64 , | -> f64 { { return   a + b   ;
} } )  ))) , (Rc::new(RefCell::new( {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"-" ) ).to_c_bytes(); __bytes.push(0); __bytes}  )), Rc::new(RefCell::new( FnPtr::<fn(f64 ,f64 ,) -> f64 >::new ( | mut a : f64 , mut b : f64 , | -> f64 { { return   a - b   ;
} } )  ))) , (Rc::new(RefCell::new( {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"*" ) ).to_c_bytes(); __bytes.push(0); __bytes}  )), Rc::new(RefCell::new( FnPtr::<fn(f64 ,f64 ,) -> f64 >::new ( | mut a : f64 , mut b : f64 , | -> f64 { { return   a * b   ;
} } )  ))) , (Rc::new(RefCell::new( {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"<" ) ).to_c_bytes(); __bytes.push(0); __bytes}  )), Rc::new(RefCell::new( FnPtr::<fn(f64 ,f64 ,) -> f64 >::new ( | mut a : f64 , mut b : f64 , | -> f64 { { return   (   a < b   ) as u8 as f64   ;
} } )  ))) , (Rc::new(RefCell::new( {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"pow" ) ).to_c_bytes(); __bytes.push(0); __bytes}  )), Rc::new(RefCell::new( FnPtr::<fn(f64 ,f64 ,) -> f64 >::new ( | mut a : f64 , mut b : f64 , | -> f64 { { return (a ).powf( b  ) ;
} } )  ))) , ] ) ))).decay()  , 5) )))) ) } ;
__v } ; libcc2rs::put_static_value(__static); let _ = ops_177.with(|_| ()); });
                {
                    let it : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::find_57 ( LvalueRef::bind(field_ptr!(ops_177.with(|v| v.as_pointer()) , __base) ) , LvalueRef ::bind ( (n ).clone() ) , ) }   )) ;
                    if {
                        temporary!(__tmp_53: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_53 = Rc::new(RefCell::new({
                                    std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double__ptr__double__double____std___cpp2rust_key_of_map_std_basic_string_char___double__ptr__double__double____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double_____true_::end_22 ( LvalueRef::bind(field_ptr!(ops_177.with(|v| v.as_pointer()) , __base) ) , )
                                }))
                            );
                            operator_ne_36(
                                LvalueRef::bind(it.as_pointer()),
                                LvalueRef::bind(__tmp_53.as_pointer()),
                            )
                        }
                    } {
                        let mut r: f64 = {
                            temporary!(__tmp_54: Value<Value_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                temporary!(__tmp_54, {
                                    Node::eval_virtual(
                                        LvalueRef::bind({
                                            std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind((  { throwing_vector_at_175 ( LvalueRef ::bind ( field_ptr!(this , c) ) , 1_usize , ) }   ).const_cast() ) , )
                                        }),
                                        __tmp_54.as_pointer(),
                                        LvalueRef::bind((e).clone()),
                                    )
                                });
                                num_174(LvalueRef::bind(__tmp_54.as_pointer()))
                            }
                        };
                        {
                            let mut i: usize = 2_usize;
                            'loop_: while i < ((*this.upgrade().deref()).c).size() {
                                'for_body: {
                                    {
                                        temporary!(__tmp_55: Value<Value_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        r = {
                                            let __callee = ( *(  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____true_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref()   ).1.borrow()  ).clone();
                                            __callee .call ( r ,   { temporary!(__tmp_55,   { Node::eval_virtual ( LvalueRef::bind(  { std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind( { ((*this .upgrade().deref()) . c ).element( i  ) }  ) , ) }   ) , __tmp_55.as_pointer() , LvalueRef ::bind ( (e ).clone() ) , ) }   ); num_174 ( LvalueRef ::bind ( __tmp_55.as_pointer() ) , ) }   , )
                                        }
                                    };
                                }
                                i.prefix_inc();
                            }
                        }
                        Value_::constructor_2(__return.clone(), r);
                        return;
                    }
                }
                if (Ptr::<i8>::from_string_literal(b"str")).with_c_str(|__s| {
                    (*n.upgrade().deref())[..(*n.upgrade().deref()).len().saturating_sub(1)] == *__s
                }) {
                    let o: Value<Stream> =
                        Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
                    let _dtor_o = DestroyGuard::new(&o);
                    {
                        let mut i: usize = 1_usize;
                        'loop_: while i < ((*this.upgrade().deref()).c).size() {
                            'for_body: {
                                {
                                    temporary!(__tmp_56: Value<Value_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                    {
                                        temporary!(__tmp_56, {
                                            Node::eval_virtual(
                                                LvalueRef::bind({
                                                    std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind( { ((*this .upgrade().deref()) . c ).element( i  ) }  ) , )
                                                }),
                                                __tmp_56.as_pointer(),
                                                LvalueRef::bind((e).clone()),
                                            )
                                        });
                                        operator_shl_172(
                                            LvalueRef::bind(o.as_pointer()),
                                            LvalueRef::bind(__tmp_56.as_pointer()),
                                        )
                                    }
                                };
                            }
                            i.prefix_inc();
                        }
                    }
                    {
                        temporary!(__tmp_57: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        Value_::constructor_3(
                            __return.clone(),
                            ParameterObject::bind(temporary!(
                                __tmp_57 = Rc::new(RefCell::new(bytes_to_string(
                                    (*o.borrow()).contents().to_vec()
                                )))
                            )),
                        )
                    };
                    return;
                }
            }
        }
        object!(f, Value_, |f| ({
            Node::eval_virtual(
                LvalueRef::bind({
                    std_unique_ptr_Node__std_default_delete_Node__::operator_arrow(LvalueRef::bind(
                        { ((*this.upgrade().deref()).c).element(0_usize) },
                    ))
                }),
                f.clone(),
                LvalueRef::bind((e).clone()),
            )
        }));
        let mut cl: Ptr<std_shared_ptr_Closure_> = { get_if_169(field_ptr!(f.as_pointer(), v)) };
        if !(!(cl).is_null()) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                    std_runtime_error::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"not callable"),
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
        object!(env, std_shared_ptr_Env_, |env| ({
            Env::child(
                LvalueRef::bind({
                    std_shared_ptr_Env_::operator_arrow(LvalueRef::bind(field_ptr!(
                        { std_shared_ptr_Closure_::operator_arrow(LvalueRef::bind((cl).clone()),) },
                        env
                    )))
                }),
                env.clone(),
            )
        }));
        {
            let mut i: usize = 0_usize;
            'loop_: while { i } < {
                ((*({ std_shared_ptr_Closure_::operator_arrow(LvalueRef::bind((cl).clone())) })
                    .upgrade()
                    .deref())
                .params)
                    .size()
            } {
                'for_body: {
                    {
                        temporary!(__tmp_58: Value<Value_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(__tmp_58, {
                                Node::eval_virtual(
                                    LvalueRef::bind({
                                        std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind((  { throwing_vector_at_175 ( LvalueRef ::bind ( field_ptr!(this , c) ) , ( i ) . wrapping_add ( 1_usize ) , ) }   ).const_cast() ) , )
                                    }),
                                    __tmp_58.as_pointer(),
                                    LvalueRef::bind((e).clone()),
                                )
                            });
                            assign!(*(  { std_map_std_basic_string_char___Value__std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value___ :: operator_index_4 ( LvalueRef::bind(field_ptr!(  { std_shared_ptr_Env_ :: operator_arrow ( LvalueRef::bind(env .as_pointer() ) , ) }   , vars) ) , LvalueRef ::bind (  { ((*( { std_shared_ptr_Closure_ :: operator_arrow ( LvalueRef::bind((  cl   ).clone()) , ) } ) .upgrade().deref()) . params ).element( i  ) }  ) , ) }   ).as_pointer()  = RvalueRef(__tmp_58))
                        }
                    };
                }
                i.prefix_inc();
            }
        }
        ({
            Node::eval_virtual(
                LvalueRef::bind(
                    field!(
                        { std_shared_ptr_Closure_::operator_arrow(LvalueRef::bind(cl),) },
                        body
                    )
                    .cloned(),
                ),
                __return.clone(),
                LvalueRef::bind(
                    ({ std_shared_ptr_Env_::operator_deref(LvalueRef::bind(env.as_pointer())) })
                        .as_pointer(),
                ),
            )
        });
        return;
    }
}
thread_local!(
    static ops_177 : Value<std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ > = { let __static: Value<std_map_std_basic_string_char___double__ptr__double__double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double__ptr__double__double____ > = libcc2rs::take_static_value() ; libcc2rs::register_static_destructor(|| Destructible::destroy(ReferenceBinding::bind_lvalue(ops_177.with(Value::clone).as_pointer()))); __static } ;
);
static ops_177_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(g, std_shared_ptr_Env_, |g| ({ make_shared_45(g.clone(),) }));
    object!(
        mut keep,
        CxxVector<std_unique_ptr_Node__std_default_delete_Node__>,
        |keep| CxxVector::construct(keep, ())
    );
    {
        temporary!(__tmp_60: Value<Box<[ Ptr< i8 > ]> > = Rc::new(RefCell::new((0..10).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_59: Value<CxxInitializerList<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<Ptr<i8>>> = temporary!(
            __tmp_59 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_60 = Rc::new(RefCell::new(Box::<[_]>::from([
                        Ptr::<i8>::from_string_literal(
                            b"(def fact (fn (n) (if (< n 2) 1 (* n (fact (- n 1))))))"
                        ),
                        Ptr::<i8>::from_string_literal(b"(fact 10)"),
                        Ptr::<i8>::from_string_literal(
                            b"(do (def add (fn (a) (fn (b) (+ a b)))) ((add 3) 4))"
                        ),
                        Ptr::<i8>::from_string_literal(b"(str \"x=\" (pow 2 10) \" \" fact)"),
                        Ptr::<i8>::from_string_literal(b"(nope)"),
                        Ptr::<i8>::from_string_literal(b"(1 2)"),
                        Ptr::<i8>::from_string_literal(b"(+ 1 \"a\")"),
                        Ptr::<i8>::from_string_literal(b"("),
                        Ptr::<i8>::from_string_literal(b"(if 0 1)"),
                        Ptr::<i8>::from_string_literal(b"(def)"),
                    ])))
                )
                .decay(),
                10
            )))
        );
        let __begin1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut src: Ptr<i8> = (*__begin1.borrow()).read();
            let o: Value<Stream> =
                Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
            let _dtor_o = DestroyGuard::new(&o);
            match ::libcc2rs::catch::<()>(
                &["St12out_of_range", "St8bad_cast", "St13runtime_error"],
                || {
                    object!(p, Parser, |p| {
                        std_basic_string_view_char__std_char_traits_char__::constructor_4(
                            field_ptr!(p.clone(), s),
                            (src).clone(),
                        );
                    });
                    {
                        temporary!(__tmp_61: Value<std_unique_ptr_Node__std_default_delete_Node__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        CxxVector::push_back(
                            &mut keep,
                            (temporary!(__tmp_61, {
                                Parser::parse(
                                    LvalueRef::bind(p.as_pointer()),
                                    __tmp_61.as_pointer(),
                                )
                            }))
                            .bind_rvalue(),
                        )
                    };
                    {
                        temporary!(__tmp_62: Value<Value_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(__tmp_62, {
                                Node::eval_virtual(
                                    LvalueRef::bind({
                                        std_unique_ptr_Node__std_default_delete_Node__ :: operator_arrow ( LvalueRef::bind((keep ).back() ) , )
                                    }),
                                    __tmp_62.as_pointer(),
                                    LvalueRef::bind(
                                        ({
                                            std_shared_ptr_Env_::operator_deref(LvalueRef::bind(
                                                g.as_pointer(),
                                            ))
                                        })
                                        .as_pointer(),
                                    ),
                                )
                            });
                            operator_shl_172(
                                LvalueRef::bind(o.as_pointer()),
                                LvalueRef::bind(__tmp_62.as_pointer()),
                            )
                        }
                    };
                    ::libcc2rs::Flow::Next
                },
            ) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    if let Some(__thrown) =
                        __caught.get::<Ptr<std_out_of_range>>("St12out_of_range")
                    {
                        {
                            (*o.borrow_mut())
                                .put_c_string(&(Ptr::<i8>::from_string_literal(b"arity")));
                        };
                    } else if let Some(__thrown) = __caught.get::<Ptr<std_bad_cast>>("St8bad_cast")
                    {
                        {
                            (*o.borrow_mut())
                                .put_c_string(&(Ptr::<i8>::from_string_literal(b"cast")));
                        };
                    } else if let Some(__thrown) =
                        __caught.get::<Ptr<std_runtime_error>>("St13runtime_error")
                    {
                        let e: Ptr<std_runtime_error> = (__thrown).clone();
                        match (
                            {
                                (*o.borrow_mut())
                                    .put_c_string(&(Ptr::<i8>::from_string_literal(b"error: ")));
                                o.as_pointer()
                            },
                            { { std_runtime_error::what_virtual(LvalueRef::bind((e).clone())) } },
                        ) {
                            (__tmp_63, mut __tmp_64) => {
                                __tmp_63.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_64)));
                            }
                        };
                    } else {
                        unreachable!()
                    }
                }
                _ => unreachable!(),
            };
            {
                temporary!(__tmp_65: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                printf!(
                    b"%s\n",
                    temporary!(
                        __tmp_65 = Rc::new(RefCell::new(bytes_to_string(
                            (*o.borrow()).contents().to_vec()
                        )))
                    )
                    .decay()
                )
            };
        }
    }
    ({
        std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___Value___std___cpp2rust_key_of_map_std_basic_string_char___Value___std_less_void___std_allocator_std_pair_const_std_basic_string_char___Value____true_::clear ( LvalueRef::bind(field_ptr!(field_ptr!(  { std_shared_ptr_Env_ :: operator_arrow ( LvalueRef::bind(g .as_pointer() ) , ) }   , vars) , __base) ) , )
    });
    0
}
pub fn allocator_max_size_178(
    _a0: LvalueRef<Const<CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_179(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_construct_180(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: LvalueRef<Const<Vec<i8>>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_181(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>>,
    mut object: Ptr<std_unique_ptr_Node__std_default_delete_Node__>,
    args: RvalueRef<std_unique_ptr_Node__std_default_delete_Node__>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std_unique_ptr_Node__std_default_delete_Node__>();
        std_unique_ptr_Node__std_default_delete_Node__::constructor_6(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_182(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: RvalueRef<Vec<i8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        __p
    };
}
pub fn allocator_destroy_183(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>>,
    mut object: Ptr<std_unique_ptr_Node__std_default_delete_Node__>,
) {
    let _a0 = _a0.as_pointer();
    {
        <std_unique_ptr_Node__std_default_delete_Node__ as Destructible>::destroy(LvalueRef::bind(
            (object).clone(),
        ))
    };
}
pub fn allocator_destroy_184(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn throwing_allocator_allocate_185(
    self_: LvalueRef<CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_unique_ptr_Node__std_default_delete_Node__> {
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
            throwing___throw_bad_alloc_186()
        };
    }
    return <CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__ > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn throwing_allocator_allocate_187(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(32usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(32usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_186()
        };
    }
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn dynamic_cast_or_throw_176(object: LvalueRef<Node>) -> LvalueRef<Const<Var>> {
    let object = object.as_pointer();
    {
        let mut p: Ptr<Var> = {
            let __p = (object).clone();
            if __p.is_null() {
                Ptr::<Var>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<Var>())
                    .map_or(Ptr::<Var>::null(), |__r| *__r.downcast().unwrap())
            }
        };
        if !(p).is_null() {
            return LvalueRef::bind(p);
        }
    }
    ({ throwing___throw_bad_cast_188() });
    panic!("ub: non-void function does not return a value")
}
pub fn throwing___throw_out_of_range_47(mut what: Ptr<i8>) {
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
pub fn throwing___throw_bad_alloc_186() {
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
pub fn throwing___throw_bad_cast_188() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_cast as ZeroInitialization>::zero_init());
            std_bad_cast::constructor_1(__p.clone());
            __p
        },
        "std::bad_cast",
        [
            ("St8bad_cast", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_variant_access_163() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_variant_access as ZeroInitialization>::zero_init());
            std_bad_variant_access::constructor_1(__p.clone());
            __p
        },
        "std::bad_variant_access",
        [
            ("St18bad_variant_access", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn allocator_operator_EqualEqual_189(
    _a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_190(
    _a0: LvalueRef<Const<CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_unique_ptr_Node__std_default_delete_Node__>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn basic_string_convert_26(
    self_: LvalueRef<Const<Vec<i8>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.const_cast();
    return {
        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            __v.as_pointer(),
            self_.decay(),
            { (*self_.upgrade().deref()).len() - 1 },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn basic_string_construct_173(
    __return: Ptr<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let view = view.const_cast();
    let _a1 = _a1.const_cast();
    __return.write({
        let mut __tmp_66 = {
            {
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __tmp_67 = {
            {
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __v = Vec::with_capacity((__tmp_67) + 1);
        (__tmp_66).with_slice(__tmp_67, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn char_traits_eq_49(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_lt_48(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { ((a.read()) as u8) as i32 } < { ((b.read()) as u8) as i32 };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn throwing_vector_at_175(
    self_: LvalueRef<Const<CxxVector<std_unique_ptr_Node__std_default_delete_Node__>>>,
    mut n: usize,
) -> LvalueRef<Const<std_unique_ptr_Node__std_default_delete_Node__>> {
    let self_ = self_.const_cast();
    if { n } >= { (*self_.upgrade().deref()).size() } {
        {
            temporary!(__tmp_69: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_70: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_68: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                throwing___throw_out_of_range_47(
                    temporary!(
                        __tmp_68 = Rc::new(RefCell::new({
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = {
                                        let mut __s = (Ptr::<i8>::from_string_literal(
                                            b"vector::_M_range_check: __n (which is ",
                                        ))
                                        .to_c_bytes();
                                        __s.extend_from_slice(
                                            &(*temporary!(
                                                __tmp_69 = Rc::new(RefCell::new(
                                                    u64::format_into(
                                                        n as u64,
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
                                    };
                                    __tmp2.pop();
                                    (Ptr::<i8>::from_string_literal(
                                        b") >= this->size() (which is ",
                                    ))
                                    .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars(
                                    (*temporary!(
                                        __tmp_70 = Rc::new(RefCell::new(
                                            u64::format_into(
                                                { ((*self_.upgrade().deref()).size()) as u64 },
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
    return LvalueRef::bind({ (*self_.upgrade().deref()).element(n) });
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_
{
    type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<Value_>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<Value_>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<FnPtr<fn(f64 ,f64 ,) -> f64 >>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for Value_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Value_::constructor_6(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Value_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Value_::constructor_7(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_Node__std_default_delete_Node__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_unique_ptr_Node__std_default_delete_Node__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___Value___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double__ptr__double__double____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_Env_ {}
libcc2rs::foreign_struct!(std_is_array_Env_);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_Closure_ {}
libcc2rs::foreign_struct!(std_is_array_Closure_);
impl CopyAssignable for std_shared_ptr_const_Env_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_Env_::copy_assign is never defined")
    }
}
impl Destructible for std_shared_ptr_const_Env_ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_shared_ptr_const_Env_::destroy is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_const_Env_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_const_Env_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_List__std_default_delete_List__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_List__std_default_delete_List__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Node__std_default_delete_Node__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Node__std_default_delete_Node__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Num__std_default_delete_Num__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Num__std_default_delete_Num__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Str__std_default_delete_Str__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Str__std_default_delete_Str__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Var__std_default_delete_Var__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Var__std_default_delete_Var__::move_assign is never defined")
    }
}
impl CopyAssignable for std_weak_ptr_Env_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Env_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_Env_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Env_::move_assign is never defined")
    }
}
impl CopyAssignable for std_weak_ptr_const_Env_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_const_Env_::copy_assign is never defined")
    }
}
impl Destructible for std_weak_ptr_const_Env_ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_weak_ptr_const_Env_::destroy is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_const_Env_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_const_Env_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = in_place_index_2.with(|_| ());
    let _ = in_place_index_3.with(|_| ());
    let _ = npos_46.with(|_| ());
    let _ = variant_npos_58.with(|_| ());
    let _ = __trivial_59.with(|_| ());
    let _ = __copies_64.with(|_| ());
    let _ = __moves_69.with(|_| ());
    let _ = __copy_assigns_74.with(|_| ());
    let _ = __move_assigns_79.with(|_| ());
    let _ = variant_size_v_92.with(|_| ());
    let _ = __cpp2rust_count_94.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_106.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_108.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_110.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_112.with(|_| ());
    let _ = __cpp2rust_is_made_first_113.with(|_| ());
    let _ = __cpp2rust_is_made_first_117.with(|_| ());
    let _ = __cpp2rust_is_made_first_121.with(|_| ());
    let _ = __cpp2rust_is_made_first_125.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_63.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_62.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_61.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_60.with(|_| ());
}
