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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false__ { type DifferenceType = i64 ; type ValueType = (Value<std_shared_ptr_int_>, Value<i32>) ; type Pointer = Ptr< (Value<std_shared_ptr_int_>, Value<i32>) > ; type Reference = LvalueRef<(Value<std_shared_ptr_int_>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true__ { type DifferenceType = i64 ; type ValueType = (Value<std_shared_ptr_int_>, Value<i32>) ; type Pointer = Ptr< (Value<std_shared_ptr_int_>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<std_shared_ptr_int_>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
pub fn __invoke_0(f: LvalueRef<Count>, args: LvalueRef<Ptr<i32>>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        Count::operator_call_1_int(LvalueRef::bind((f).clone()), args.read());
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<std_shared_ptr_int_>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__::constructor_2_1(
                __p.clone(),
                { *args_1.upgrade().deref() },
                LvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
    args: LvalueRef<Const<std_shared_ptr_int_>>,
) -> Ptr<std___cpp2rust_hash_node_std_shared_ptr_int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_hash_node_std_shared_ptr_int__ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_hash_node_std_shared_ptr_int__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<std_shared_ptr_int_>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>>,
    args: RvalueRef<(Value<std_shared_ptr_int_>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
    args: LvalueRef<std_shared_ptr_int_>,
) -> Ptr<std___cpp2rust_hash_node_std_shared_ptr_int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_hash_node_std_shared_ptr_int__ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_hash_node_std_shared_ptr_int__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
    args: RvalueRef<std_shared_ptr_int_>,
) -> Ptr<std___cpp2rust_hash_node_std_shared_ptr_int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_hash_node_std_shared_ptr_int__ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_hash_node_std_shared_ptr_int__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_7(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__>,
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
pub fn __cpp2rust_delete_8(
    allocator: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_shared_ptr_int__>,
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
pub fn __cpp2rust_copied_9(
    __return: Ptr<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_10(
    __return: Ptr<CxxAllocator<std_shared_ptr_int_>>,
    allocator: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_11(
    a: LvalueRef<Const<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_12(
    a: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
    b: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_13(
    a: LvalueRef<Const<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_14(
    a: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
    b: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_15(
    allocator: LvalueRef<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_16(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    other: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_17(
    allocator: LvalueRef<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_18(
    allocator: LvalueRef<CxxAllocator<std_shared_ptr_int_>>,
    other: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_>>>,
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
pub struct std_equal_to_std_shared_ptr_int__ {}
impl std_equal_to_std_shared_ptr_int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_shared_ptr_int_>>,
        b: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { operator_eq_19(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std___control_block_ptr_ {}
impl std_less_std___control_block_ptr_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Ptr<std___control_block>>>,
        b: LvalueRef<Const<Ptr<std___control_block>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } < { b.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_std_shared_ptr_int__ {}
impl std___cpp2rust_key_of_set_std_shared_ptr_int__ {
    pub fn key(
        value: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> LvalueRef<Const<std_shared_ptr_int_>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_shared_ptr_int___int_ {}
impl std___cpp2rust_key_of_map_std_shared_ptr_int___int_ {
    pub fn key(
        value: LvalueRef<Const<(Value<std_shared_ptr_int_>, Value<i32>)>>,
    ) -> LvalueRef<Const<std_shared_ptr_int_>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_7 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_shared_ptr_int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<std_shared_ptr_int_>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_shared_ptr_int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<std_shared_ptr_int_>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_shared_ptr_int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<std_shared_ptr_int_> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_8 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_shared_ptr_int__>::null() , __allocator_ : Ptr::<CxxAllocator<std_shared_ptr_int_>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int____std_pair_const_std_shared_ptr_int___int___std_allocator_std_pair_const_std_shared_ptr_int___int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_shared_ptr_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_shared_ptr_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_shared_ptr_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_shared_ptr_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_shared_ptr_int___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int____ { position : <std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_shared_ptr_int____std_shared_ptr_int___std_allocator_std_shared_ptr_int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<std_shared_ptr_int_>, Value<i32>)>>,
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
impl std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ {
    pub fn constructor_1_3(
        this: Ptr<Self>,
        args: RvalueRef<(Value<std_shared_ptr_int_>, Value<i32>)>,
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
impl std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<std_shared_ptr_int_>>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            std_shared_ptr_int_::constructor_10(
                (field_ptr!(this, value)).with(|__p| __p.0.as_pointer()),
                LvalueRef::bind((key).clone()),
            );
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(56)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(24)]
    pub value: (Value<std_shared_ptr_int_>, Value<i32>),
}
impl std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__>>,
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
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__>,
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
pub fn __cpp2rust_tree_next_20(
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
pub fn __cpp2rust_tree_previous_21(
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
pub fn __cpp2rust_tree_replace_22(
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
pub fn __cpp2rust_tree_rotate_left_23(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_22((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_24(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_22((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_25(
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
                    __cpp2rust_tree_rotate_left_23((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_24((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_24((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_23((header).clone(), (grandparent).clone())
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<std_shared_ptr_int_>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__, __base))) , value) ) ;
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<(Value<std_shared_ptr_int_>, Value<i32>)> {
        let this = this.const_cast();
        return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__, __base))) , value)   ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_>
    {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_20(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_20(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<std_shared_ptr_int_>, Value<i32>);
    type Pointer = Ptr<(Value<std_shared_ptr_int_>, Value<i32>)>;
    type Reference = LvalueRef<(Value<std_shared_ptr_int_>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<std_shared_ptr_int_>, Value<i32>);
    type Pointer = Ptr<(Value<std_shared_ptr_int_>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<std_shared_ptr_int_>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_26(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_owner_less_std_shared_ptr_int__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<std_shared_ptr_int_>, Value<i32>)>,
}
impl std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_owner_less_std_shared_ptr_int__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_9 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_shared_ptr_int_ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__lower_bound_81_class_std_shared_ptr_int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_0 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_26 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) }   ) } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__new_77_struct_std_pair_const_class_std_shared_ptr_int___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<std_shared_ptr_int_ >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_shared_ptr_int___int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_shared_ptr_int_ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_owner_less_std_shared_ptr_int__ :: operator_call_1 ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_21 ( (parent ).clone() , ) }   ;
} return if   { std_owner_less_std_shared_ptr_int__ :: operator_call_1 ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_owner_less_std_shared_ptr_int__ :: operator_call_1 ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_shared_ptr_int___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_25 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_shared_ptr_int___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ =   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_shared_ptr_int___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_2,   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__new_77_const_struct_std_pair_const_class_std_shared_ptr_int___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std___cpp2rust_mapped_const_class_std_shared_ptr_int__ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<std_shared_ptr_int_ >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return   { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_class_std_shared_ptr_int___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<std_shared_ptr_int_>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_shared_ptr_int___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<std_shared_ptr_int_>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_shared_ptr_int___int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_shared_ptr_int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_shared_ptr_int_ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_owner_less_std_shared_ptr_int__ :: operator_call_1 ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_owner_less_std_shared_ptr_int__,
}
impl std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_ , }
impl std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_4 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_shared_ptr_int_ >>, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.const_cast(); return LvalueRef ::bind ( { temporary!(__tmp_4: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(( *( *temporary!(__tmp_4,   { std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___::try_emplace_10 ( LvalueRef::bind(this.clone()) , __tmp_4.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_10 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_>, Value<bool>) > , key: LvalueRef<Const<std_shared_ptr_int_ >>, ) { let this = this.as_pointer(); let key = key.const_cast();   { std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___::__try_emplace_18_const_class_std_shared_ptr_int__ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} fn __try_emplace_18_const_class_std_shared_ptr_int__ref ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_>, Value<bool>) > , key: LvalueRef<Const<std_shared_ptr_int_ >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_5: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_5 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::__new_77_struct_std___cpp2rust_mapped_const_class_std_shared_ptr_int__ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_shared_ptr_int__ {}
impl std_hash_std_shared_ptr_int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> usize {
        let this = this.const_cast();
        let p = p.const_cast();
        return {
            temporary!(__tmp_6: Value<std_hash_int_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_hash_int_ptr_::operator_call(
                    LvalueRef::bind(temporary!(
                        __tmp_6 = Rc::new(RefCell::new(<std_hash_int_ptr_>::default()))
                    )),
                    { std_shared_ptr_int_::get(LvalueRef::bind((p).clone())) },
                )
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_int_ptr_ {}
impl std_hash_int_ptr_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) -> usize {
        let this = this.const_cast();
        return p.to_int();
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Tree_ {}
impl std_default_delete_Tree_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Tree_>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(40usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Shape_ {}
impl std_default_delete_Shape_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Shape>) {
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
pub struct std_default_delete_Square_ {}
impl std_default_delete_Square_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Square>) {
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr_
{}
impl std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr_ {
    pub fn operator_call_3_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        mut p: Ptr<Vec<i8>>,
    ) {
        let this = this.const_cast();
        const _: () = assert!(32usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                for __i in (0..__p.len()).rev() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
                }
                __p.delete();
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_const_intarrarr_ {}
impl std_default_delete_const_intarrarr_ {
    pub fn operator_call_3_const_int(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Tree_>,
        _a1: LvalueRef<std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_>,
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
pub struct std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Tree_>,
}
impl std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Tree_>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Tree_>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Tree_> =
            Rc::new(RefCell::new(<std_default_delete_Tree_>::default()));
        std_default_delete_Tree_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<Tree_>) {
        let this = this.as_pointer();
        let mut old: Ptr<Tree_> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __assign_8_struct_Tree_ptr_struct_std_default_delete_struct_Tree__1(
        this: LvalueRef<Self>,
        mut p: Ptr<Tree_>,
        _a1: LvalueRef<std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl Default for std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_ {
                pointer_: Ptr::<Tree_>::null(),
            }
        }
    }
}
impl std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Shape>,
        _a1: LvalueRef<std___unique_ptr_data_Square_ptr__std_default_delete_Square___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
impl std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        mut p: Ptr<Shape>,
        _a1: LvalueRef<std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_>,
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
pub struct std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Shape>,
}
impl std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Shape>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Shape>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Shape_> =
            Rc::new(RefCell::new(<std_default_delete_Shape_>::default()));
        std_default_delete_Shape_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<Shape>) {
        let this = this.as_pointer();
        let mut old: Ptr<Shape> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __assign_8_struct_Shape_ptr_struct_std_default_delete_struct_Shape__1(
        this: LvalueRef<Self>,
        mut p: Ptr<Shape>,
        _a1: LvalueRef<std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Square_ptr__std_default_delete_Square___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Square>,
}
impl std___unique_ptr_data_Square_ptr__std_default_delete_Square___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Square>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Square>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Square_> =
            Rc::new(RefCell::new(<std_default_delete_Square_>::default()));
        std_default_delete_Square_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std___unique_ptr_data_int_ptr__Count__false_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>, deleter: LvalueRef<Const<Count>>) {
        let deleter = deleter.const_cast();
        field!(this, pointer_).write((p).clone());
        field!(this, deleter_).write((*deleter.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___unique_ptr_data_int_ptr__Count__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub deleter_: Count,
}
impl std___unique_ptr_data_int_ptr__Count__false_ {
    pub fn __get_5(this: LvalueRef<Self>) -> LvalueRef<Count> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, deleter_));
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        Count::operator_call_1_int(LvalueRef::bind(field_ptr!(this, deleter_)), (p).clone());
    }
}
impl std___unique_ptr_data_int_ptr__Count_ref__false_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>, deleter: LvalueRef<Count>) {
        let deleter = deleter.as_pointer();
        field!(this, pointer_).write((p).clone());
        field!(this, deleter_).write((deleter).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___unique_ptr_data_int_ptr__Count_ref__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub deleter_: Ptr<Count>,
}
impl std___unique_ptr_data_int_ptr__Count_ref__false_ {
    pub fn __get_5(this: LvalueRef<Self>) -> LvalueRef<Count> {
        let this = this.as_pointer();
        return LvalueRef::bind((field!(this, deleter_).cloned()).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        Count::operator_call_1_int(
            LvalueRef::bind((field!(this, deleter_).cloned()).clone()),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Vec<i8>>,
}
impl std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr___true_ { pub  fn constructor_2(this: Ptr<Self>, mut p: Ptr< Vec<i8> > , ) { field!(this, pointer_).write((p ).clone() ); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr_ > = Rc::new(RefCell::new(<std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr_ >::default() )) ;
;
;
std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr_ :: operator_call_3_class_std_basic_string_char_ ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} pub fn __reset ( this: LvalueRef<Self> , mut p : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); let mut old : Ptr< Vec<i8> > = field!(this , pointer_).cloned() ;
;
;
field!(this , pointer_) .write( (p ).clone() ) ;
if ! ( ( old ).is_null() ) {   { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr___true_::__destroy ( LvalueRef::bind(this.clone()) , (old ).clone() , ) }   ;
} } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_const_int_ptr__std_default_delete_const_intarrarr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_const_int_ptr__std_default_delete_const_intarrarr___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_const_intarrarr_> = Rc::new(RefCell::new(
            <std_default_delete_const_intarrarr_>::default(),
        ));
        std_default_delete_const_intarrarr_::operator_call_3_const_int(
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
    pub fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut p: Ptr<i32> = field!(this, pointer_).cloned();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(other, pointer_).write((p).clone());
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
impl std_unique_ptr_Tree__std_default_delete_Tree__ {
    pub fn construct_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_>::default());
    }
}
impl std_unique_ptr_Tree__std_default_delete_Tree__ {
    pub fn constructor_2_2(this: Ptr<Self>, mut _a0: AnyPtr) {
        field!(this, data_)
            .write(<std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_>::default());
    }
}
impl std_unique_ptr_Tree__std_default_delete_Tree__ {
    pub fn constructor_3_3(this: Ptr<Self>, mut p: Ptr<Tree_>) {
        std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_::constructor_2(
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
pub struct std_unique_ptr_Tree__std_default_delete_Tree__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_,
}
impl std_unique_ptr_Tree__std_default_delete_Tree__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Tree__std_default_delete_Tree__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_Tree__std_default_delete_Tree__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Tree_> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(field!(this, data_), pointer_).cloned()).is_null());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Tree_> {
        let this = this.as_pointer();
        let mut p: Ptr<Tree_> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Tree_>::null());
        return p;
    }
    pub fn reset(this: LvalueRef<Self>, mut p: Ptr<Tree_>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_::__reset(
                LvalueRef::bind(field_ptr!(this, data_)),
                (p).clone(),
            )
        };
    }
}
impl Destructible for std_unique_ptr_Tree__std_default_delete_Tree__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Tree_>::null());
    }
}
impl MoveAssignable for std_unique_ptr_Tree__std_default_delete_Tree__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Tree__std_default_delete_Tree__>,
    ) -> LvalueRef<std_unique_ptr_Tree__std_default_delete_Tree__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_Tree_ptr__std_default_delete_Tree___true_::__assign_8_struct_Tree_ptr_struct_std_default_delete_struct_Tree__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_Tree__std_default_delete_Tree__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_unique_ptr_Shape__std_default_delete_Shape__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Shape>) {
        std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_Shape__std_default_delete_Shape__ {
    pub fn constructor_7_2(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Square__std_default_delete_Square__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_Square__std_default_delete_Square__::release(LvalueRef::bind(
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
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Shape__std_default_delete_Shape__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_,
}
impl std_unique_ptr_Shape__std_default_delete_Shape__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::constructor_4_2(
            field_ptr!(this, data_),
            {
                std_unique_ptr_Shape__std_default_delete_Shape__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Shape> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Shape> {
        let this = this.as_pointer();
        let mut p: Ptr<Shape> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Shape>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Shape__std_default_delete_Shape__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Shape>::null());
    }
}
impl MoveAssignable for std_unique_ptr_Shape__std_default_delete_Shape__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
    ) -> LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__assign_8_struct_Shape_ptr_struct_std_default_delete_struct_Shape__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_Shape__std_default_delete_Shape__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_unique_ptr_Square__std_default_delete_Square__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Square>) {
        std___unique_ptr_data_Square_ptr__std_default_delete_Square___true_::constructor_2(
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
pub struct std_unique_ptr_Square__std_default_delete_Square__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Square_ptr__std_default_delete_Square___true_,
}
impl std_unique_ptr_Square__std_default_delete_Square__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<Square> {
        let this = this.as_pointer();
        let mut p: Ptr<Square> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Square>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Square__std_default_delete_Square__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Square_ptr__std_default_delete_Square___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Square>::null());
    }
}
impl std_unique_ptr_int__Count_ {
    pub fn constructor_4_1(this: Ptr<Self>, mut p: Ptr<i32>, deleter: LvalueRef<Const<Count>>) {
        let deleter = deleter.const_cast();
        std___unique_ptr_data_int_ptr__Count__false_::constructor_3_1(
            field_ptr!(this, data_),
            (p).clone(),
            LvalueRef::bind((deleter).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_unique_ptr_int__Count_ {
    #[offset(0)]
    #[byte_size(16)]
    data_: std___unique_ptr_data_int_ptr__Count__false_,
}
impl std_unique_ptr_int__Count_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn get_deleter_18(this: LvalueRef<Self>) -> LvalueRef<Count> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std___unique_ptr_data_int_ptr__Count__false_::__get_5(LvalueRef::bind(field_ptr!(
                    this, data_
                )))
            })
            .as_pointer(),
        );
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(field!(this, data_), pointer_).cloned()).is_null());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_int__Count_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int_ptr__Count__false_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl std_unique_ptr_int__Count_ref_ {
    pub fn constructor_4_1(this: Ptr<Self>, mut p: Ptr<i32>, deleter: LvalueRef<Count>) {
        let deleter = deleter.as_pointer();
        std___unique_ptr_data_int_ptr__Count_ref__false_::constructor_3_1(
            field_ptr!(this, data_),
            (p).clone(),
            LvalueRef::bind((deleter).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_unique_ptr_int__Count_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    data_: std___unique_ptr_data_int_ptr__Count_ref__false_,
}
impl std_unique_ptr_int__Count_ref_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn get_deleter_18(this: LvalueRef<Self>) -> LvalueRef<Count> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std___unique_ptr_data_int_ptr__Count_ref__false_::__get_5(LvalueRef::bind(
                    field_ptr!(this, data_),
                ))
            })
            .as_pointer(),
        );
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_int__Count_ref_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int_ptr__Count_ref__false_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ { pub  fn constructor_3_1(this: Ptr<Self>, mut p: Ptr< Vec<i8> > , ) { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr___true_ , }
impl std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ { pub fn operator_index ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> LvalueRef<Vec<i8> > { let this = this.const_cast(); return LvalueRef ::bind ( field!(field!(this , data_), pointer_).cloned() . offset ( ( i ) as isize ) ) ;
} pub fn get ( this: LvalueRef<Const<Self>> , ) -> Ptr< Vec<i8> > { let this = this.const_cast(); return field!(field!(this , data_), pointer_).cloned() ;
} pub fn reset ( this: LvalueRef<Self> , mut _a0 : AnyPtr , ) { let this = this.as_pointer();   { std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__::reset_20_class_std_basic_string_char__ptr_void ( LvalueRef::bind(this.clone()) , Ptr::<Vec<i8>>::null() , ) }   ;
} pub fn reset_20_class_std_basic_string_char__ptr_void ( this: LvalueRef<Self> , mut p : Ptr< Vec<i8> > , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr___true_::__reset ( LvalueRef::bind(field_ptr!(this , data_) ) , (p ).clone() , ) }   ;
} }
impl Destructible for std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(field!(this , data_), pointer_).cloned() ).is_null() ) {   { std___unique_ptr_data_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , ) }   ;
} field!(field!(this , data_), pointer_) .write( Ptr::<Vec<i8>>::null() ) ;
} }
impl std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_const_int_ptr__std_default_delete_const_intarrarr___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_const_int_ptr__std_default_delete_const_intarrarr___true_,
}
impl std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__ {
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field!(field!(this, data_), pointer_)
                .cloned()
                .offset((i) as isize),
        );
    }
}
impl Destructible for std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_const_int_ptr__std_default_delete_const_intarrarr___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn construct_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_2_2(this: Ptr<Self>, mut _a0: AnyPtr) {
        field!(this, data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_3(this: Ptr<Self>, mut p: Ptr<i32>) {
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
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(field!(this, data_), pointer_).cloned()).is_null());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
    pub fn reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
                LvalueRef::bind(field_ptr!(this, data_)),
                (p).clone(),
            )
        };
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__swap(
                LvalueRef::bind(field_ptr!(this, data_)),
                LvalueRef::bind(field_ptr!(other, data_)),
            )
        };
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
pub fn operator_eq_28(
    a: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    b: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { { std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind((a).clone())) } }
        == { { std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind((b).clone())) } };
}
pub fn operator_eq_29(
    p: LvalueRef<Const<std_unique_ptr_Tree__std_default_delete_Tree__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_unique_ptr_Tree__std_default_delete_Tree__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn make_unique_30(__return: Ptr<std_unique_ptr_Square__std_default_delete_Square__>) {
    std_unique_ptr_Square__std_default_delete_Square__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Square as ZeroInitialization>::zero_init());
        Square::constructor_1(__p.clone());
        __p
    });
    return;
}
pub fn make_unique_31(__return: Ptr<std_unique_ptr_Tree__std_default_delete_Tree__>) {
    std_unique_ptr_Tree__std_default_delete_Tree__::constructor_3_3(__return.clone(), {
        let __p = Ptr::alloc(<Tree_ as ZeroInitialization>::zero_init());
        Tree_::constructor_1(__p.clone());
        __p
    });
    return;
}
pub fn make_unique_32(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_3(
        __return.clone(),
        Ptr::alloc(args.read()),
    );
    return;
}
pub fn make_unique_33(
    __return: Ptr< std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ >,
    mut size: usize,
) {
    std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__::constructor_3_1(__return.clone(), Ptr::alloc_array((0..( { checked_array_size_34 ( size , ) } ) ).map(|_| vec![0]).collect::<Box<[Vec<i8> ]>>()) ) ;
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_Tree_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Tree_>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_Tree_ {}
impl std_shared_ptr_int_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write({ std_shared_ptr_int_::__new_block_40_int((p).clone(), FalseType) });
        {
            std_shared_ptr_int_::__share_this_44_int(LvalueRef::bind(this.clone()), (p).clone())
        };
    }
}
impl std_shared_ptr_int_ {
    pub fn constructor_4_2(this: Ptr<Self>, mut p: Ptr<i32>, deleter: Count) {
        let deleter: Value<Count> = Rc::new(RefCell::new(deleter));
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(
            ({
                let __p = Ptr::alloc(
                    <std___deleter_block_int_ptr__Count_ as ZeroInitialization>::zero_init(),
                );
                std___deleter_block_int_ptr__Count_::constructor_1(
                    __p.clone(),
                    (p).clone(),
                    LvalueRef::bind(deleter.as_pointer()),
                );
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
        );
        {
            std_shared_ptr_int_::__share_this_44_int(LvalueRef::bind(this.clone()), (p).clone())
        };
    }
}
impl std_shared_ptr_int_ {
    pub fn constructor_8_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
        mut p: Ptr<i32>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
}
impl std_shared_ptr_int_ {
    pub fn constructor_14_4(this: Ptr<Self>, other: LvalueRef<Const<std_weak_ptr_int_>>) {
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
impl std_shared_ptr_int_ {
    pub fn constructor_16_5(this: Ptr<Self>, other: RvalueRef<std_unique_ptr_int__Count_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(Ptr::<i32>::null());
        field!(this, block_).write(Ptr::<std___control_block>::null());
        if !(({ std_unique_ptr_int__Count_::get(LvalueRef::bind((other).clone())) }).is_null()) {
            let copy: Value<Count> = Rc::new(RefCell::new(
                (*({
                    std_unique_ptr_int__Count_::get_deleter_18(LvalueRef::bind((other).clone()))
                })
                .as_pointer()
                .upgrade()
                .deref())
                .clone(),
            ));
            let __rhs = ({
                let __p = Ptr::alloc(
                    <std___deleter_block_int_ptr__Count_ as ZeroInitialization>::zero_init(),
                );
                std___deleter_block_int_ptr__Count_::constructor_1(
                    __p.clone(),
                    { std_unique_ptr_int__Count_::get(LvalueRef::bind((other).clone())) },
                    LvalueRef::bind(copy.as_pointer()),
                );
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base));
            field!(this, block_).write(__rhs);
            let __rhs = { std_unique_ptr_int__Count_::get(LvalueRef::bind((other).clone())) };
            field!(this, pointer_).write(__rhs);
            {
                std_shared_ptr_int_::__share_this_44_int(LvalueRef::bind(this.clone()), {
                    std_unique_ptr_int__Count_::release(LvalueRef::bind((other).clone()))
                })
            };
        }
    }
}
impl std_shared_ptr_int_ {
    pub fn constructor_16_6(this: Ptr<Self>, other: RvalueRef<std_unique_ptr_int__Count_ref_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(Ptr::<i32>::null());
        field!(this, block_).write(Ptr::<std___control_block>::null());
        if !(({ std_unique_ptr_int__Count_ref_::get(LvalueRef::bind((other).clone())) }).is_null())
        {
            let copy: Value<Ptr<Count>> = Rc::new(RefCell::new(
                (({
                    std_unique_ptr_int__Count_ref_::get_deleter_18(LvalueRef::bind((other).clone()))
                })
                .as_pointer())
                .bind_lvalue()
                .as_pointer(),
            ));
            let __rhs = ({ let __p = Ptr::alloc(<std___deleter_block_int_ptr__std_reference_wrapper_Count__  as ZeroInitialization>::zero_init()); std___deleter_block_int_ptr__std_reference_wrapper_Count__::constructor_1(__p.clone(),   { std_unique_ptr_int__Count_ref_::get ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef::bind(copy .as_pointer() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
            field!(this, block_).write(__rhs);
            let __rhs = { std_unique_ptr_int__Count_ref_::get(LvalueRef::bind((other).clone())) };
            field!(this, pointer_).write(__rhs);
            {
                std_shared_ptr_int_::__share_this_44_int(LvalueRef::bind(this.clone()), {
                    std_unique_ptr_int__Count_ref_::release(LvalueRef::bind((other).clone()))
                })
            };
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: AnyPtr) {
        field!(this, pointer_).write(Ptr::<i32>::null());
        field!(this, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_int_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_12(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_int_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<i32>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_int_>) {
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
            temporary!(__tmp_7: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_7 = Rc::new(RefCell::new(<std_shared_ptr_int_>::default()))
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, pointer_).cloned());
    }
    pub fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return if (field!(this, block_).cloned()).is_null() {
            0_i64
        } else {
            ::libcc2rs::atomic_load(field_ptr!(field!(this, block_).cloned(), uses))
        };
    }
    pub fn __block(this: LvalueRef<Const<Self>>) -> Ptr<std___control_block> {
        let this = this.const_cast();
        return field!(this, block_).cloned();
    }
    pub fn owner_before_36_int(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            temporary!(__tmp_8: Value<std_less_std___control_block_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_less_std___control_block_ptr_::operator_call(
                    LvalueRef::bind(temporary!(
                        __tmp_8 =
                            Rc::new(RefCell::new(<std_less_std___control_block_ptr_>::default()))
                    )),
                    LvalueRef::bind(field_ptr!(this, block_)),
                    LvalueRef::bind(field_ptr!(other, block_)),
                )
            }
        };
    }
    fn __new_block_40_int(mut p: Ptr<i32>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___pointer_block_int_ as ZeroInitialization>::zero_init());
                    std___pointer_block_int_::constructor_1(__p.clone(), (p).clone());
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
                p.delete();
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_int_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<i32>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_int(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_int_::__share_43_int_struct_std_integral_constant__Bool__false_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0_i64,
            )
        };
    }
}
impl Destructible for std_shared_ptr_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_int_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_9: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_9,
                        std_shared_ptr_int_::constructor_10(
                            __tmp_9.as_pointer(),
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
impl MoveAssignable for std_shared_ptr_int_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_int_>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_10: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_10,
                        std_shared_ptr_int_::constructor_12(
                            __tmp_10.as_pointer(),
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
impl Default for std_shared_ptr_int_ {
    fn default() -> Self {
        {
            std_shared_ptr_int_ {
                pointer_: Ptr::<i32>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Vec<i8>>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Vec<i8>> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn constructor_17(
        this: Ptr<Self>,
        _a0: TrueType,
        mut p: Ptr<Vec<i8>>,
        mut block: Ptr<std___control_block>,
    ) {
        let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write((block).clone());
        {
            std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::__share_this_44_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
    }
    fn __share_43_class_std_basic_string_char__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Vec<i8>>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_class_std_basic_string_char_(this: LvalueRef<Self>, mut p: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::__share_43_class_std_basic_string_char__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible
    for std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_intarrarr_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_intarrarr_ {
    pub fn constructor_17(
        this: Ptr<Self>,
        _a0: TrueType,
        mut p: Ptr<i32>,
        mut block: Ptr<std___control_block>,
    ) {
        let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write((block).clone());
        {
            std_shared_ptr_intarrarr_::__share_this_44_int(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
    pub fn operator_index_32_int(this: LvalueRef<Const<Self>>, mut i: isize) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, pointer_).cloned().offset((i) as isize));
    }
    fn __share_43_int_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<i32>,
        _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<TrueType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_int(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_intarrarr_::__share_43_int_struct_std_integral_constant__Bool__true_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                TrueType,
                0_i64,
            )
        };
    }
}
impl Destructible for std_shared_ptr_intarrarr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_intarr3arr_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_intarr3arr_ {
    pub fn constructor_17(
        this: Ptr<Self>,
        _a0: TrueType,
        mut p: Ptr<i32>,
        mut block: Ptr<std___control_block>,
    ) {
        let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write((block).clone());
        {
            std_shared_ptr_intarr3arr_::__share_this_44_int(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
    pub fn operator_index_32_int(this: LvalueRef<Const<Self>>, mut i: isize) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, pointer_).cloned().offset((i) as isize));
    }
    fn __share_43_int_struct_std_integral_constant__Bool__true_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<i32>,
        _a1: TrueType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<TrueType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_int(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_intarr3arr_::__share_43_int_struct_std_integral_constant__Bool__true_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                TrueType,
                0_i64,
            )
        };
    }
}
impl Destructible for std_shared_ptr_intarr3arr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl std_shared_ptr_Thrower_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Thrower>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write({
            std_shared_ptr_Thrower_::__new_block_40_struct_Thrower((p).clone(), FalseType)
        });
        {
            std_shared_ptr_Thrower_::__share_this_44_struct_Thrower(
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
pub struct std_shared_ptr_Thrower_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Thrower>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_Thrower_ {
    fn __new_block_40_struct_Thrower(
        mut p: Ptr<Thrower>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(1usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p = Ptr::alloc(
                        <std___pointer_block_Thrower_ as ZeroInitialization>::zero_init(),
                    );
                    std___pointer_block_Thrower_::constructor_1(__p.clone(), (p).clone());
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
                p.delete();
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_struct_Thrower_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Thrower>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_struct_Thrower(this: LvalueRef<Self>, mut p: Ptr<Thrower>) {
        let this = this.as_pointer();
        {
            std_shared_ptr_Thrower_::__share_43_struct_Thrower_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_Thrower_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_weak_ptr_Tree_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Tree_>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_weak_ptr_Tree_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for std_weak_ptr_Tree_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release_weak(field!(this, block_).cloned())
        };
    }
}
impl Default for std_weak_ptr_Tree_ {
    fn default() -> Self {
        {
            std_weak_ptr_Tree_ {
                pointer_: Ptr::<Tree_>::null(),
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
pub struct std_weak_ptr_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_weak_ptr_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for std_weak_ptr_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release_weak(field!(this, block_).cloned())
        };
    }
}
impl Default for std_weak_ptr_int_ {
    fn default() -> Self {
        {
            std_weak_ptr_int_ {
                pointer_: Ptr::<i32>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<
                std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___,
            >,
        >,
    ) {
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
pub struct std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Vec<i8>>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return if (field!(this, block_).cloned()).is_null() {
            0_i64
        } else {
            ::libcc2rs::atomic_load(field_ptr!(field!(this, block_).cloned(), uses))
        };
    }
}
impl Destructible
    for std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release_weak(field!(this, block_).cloned())
        };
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
pub struct std___pointer_block_Thrower_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<Thrower>,
}
impl std___pointer_block_Thrower_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Thrower_>(c"St15__pointer_blockI7ThrowerE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_Thrower_>(offset_of_field!(
                std___pointer_block_Thrower_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Thrower_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_Thrower_>(offset_of_field!(
                std___pointer_block_Thrower_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_Thrower_>(offset_of_field!(
                std___pointer_block_Thrower_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_Thrower_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_Thrower_>(
                    offset_of_field!(std___pointer_block_Thrower_, __base),
                ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_Thrower_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_Thrower_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_Thrower_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Thrower_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_Thrower_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Thrower_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Thrower>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_Thrower_::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, pointer_).cloned().delete();
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_Thrower_>>) {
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
            .write(VPtr::new(&std___pointer_block_Thrower_::__VTABLE_0));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_Thrower_>) {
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
            .write(VPtr::new(&std___pointer_block_Thrower_::__VTABLE_0));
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
pub struct std___pointer_block_int_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
}
impl std___pointer_block_int_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_int_>(c"St15__pointer_blockIiE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_int_>(offset_of_field!(
                std___pointer_block_int_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_int_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_int_>(offset_of_field!(
                std___pointer_block_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_int_>(offset_of_field!(
                std___pointer_block_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_int_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_int_>(offset_of_field!(
                    std___pointer_block_int_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_int_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_int_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_int_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, pointer_).cloned().delete();
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_int_>>) {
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
            .write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_int_>) {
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
            .write(VPtr::new(&std___pointer_block_int_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___deleter_block_int_ptr__Count_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(32)]
    #[byte_size(8)]
    deleter_: Count,
}
impl std___deleter_block_int_ptr__Count_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___deleter_block_int_ptr__Count_>(
            c"St15__deleter_blockIPi5CountE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___deleter_block_int_ptr__Count_>(
                offset_of_field!(std___deleter_block_int_ptr__Count_, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___deleter_block_int_ptr__Count_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___deleter_block_int_ptr__Count_>(
                offset_of_field!(std___deleter_block_int_ptr__Count_, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___deleter_block_int_ptr__Count_>(
                offset_of_field!(std___deleter_block_int_ptr__Count_, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___deleter_block_int_ptr__Count_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___deleter_block_int_ptr__Count_>(
                    offset_of_field!(std___deleter_block_int_ptr__Count_, __base),
                ),
            ))
        },
        deleter: |__this, __a0| {
            std___deleter_block_int_ptr__Count_::deleter(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___deleter_block_int_ptr__Count_>(
                        offset_of_field!(std___deleter_block_int_ptr__Count_, __base),
                    ),
                ),
                __a0,
            )
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___deleter_block_int_ptr__Count_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn deleter_virtual(
        this: LvalueRef<std___deleter_block_int_ptr__Count_>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> AnyPtr {
        std___control_block::deleter_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl std___deleter_block_int_ptr__Count_ {
    fn delete_virtual(__p: Ptr<std___deleter_block_int_ptr__Count_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr__Count_ {
    fn destroy_virtual(this: LvalueRef<std___deleter_block_int_ptr__Count_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr__Count_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i32>, deleter: LvalueRef<Count>) {
        let deleter = deleter.as_pointer();
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___deleter_block_int_ptr__Count_::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
        field!(this, deleter_).write((*deleter.upgrade().deref()).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        Count::operator_call_1_int(
            LvalueRef::bind(field_ptr!(this, deleter_)),
            field!(this, pointer_).cloned(),
        );
    }
    pub fn deleter(this: LvalueRef<Self>, type_: LvalueRef<Const<std_type_info>>) -> AnyPtr {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let type_ = type_.const_cast();
        return if {
            std_type_info::operator_eq(
                LvalueRef::bind((type_).clone()),
                LvalueRef::bind(
                    ({ type_info_of_35(Ptr::<i8>::from_string_literal(b"5Count")) }).const_cast(),
                ),
            )
        } {
            (field_ptr!(this, deleter_)).to_any()
        } else {
            AnyPtr::default()
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___deleter_block_int_ptr__Count_>>,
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
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___deleter_block_int_ptr__Count_::__VTABLE_0));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
        field!(this, deleter_).write(field!(_a0, deleter_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___deleter_block_int_ptr__Count_>) {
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
            .write(VPtr::new(&std___deleter_block_int_ptr__Count_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
        field!(this, deleter_).write({ (*_a0.upgrade().deref()).deleter_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___deleter_block_int_ptr__std_reference_wrapper_Count__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(32)]
    #[byte_size(8)]
    deleter_: Ptr<Count>,
}
impl std___deleter_block_int_ptr__std_reference_wrapper_Count__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___deleter_block_int_ptr__std_reference_wrapper_Count__>(
            c"St15__deleter_blockIPiSt17reference_wrapperI5CountEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___deleter_block_int_ptr__std_reference_wrapper_Count__>(
                    offset_of_field!(
                        std___deleter_block_int_ptr__std_reference_wrapper_Count__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___deleter_block_int_ptr__std_reference_wrapper_Count__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___deleter_block_int_ptr__std_reference_wrapper_Count__>(
                    offset_of_field!(
                        std___deleter_block_int_ptr__std_reference_wrapper_Count__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___deleter_block_int_ptr__std_reference_wrapper_Count__>(
                    offset_of_field!(
                        std___deleter_block_int_ptr__std_reference_wrapper_Count__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___deleter_block_int_ptr__std_reference_wrapper_Count__::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___deleter_block_int_ptr__std_reference_wrapper_Count__>(
                        offset_of_field!(
                            std___deleter_block_int_ptr__std_reference_wrapper_Count__,
                            __base
                        ),
                    ),
            ))
        },
        deleter: |__this, __a0| {
            std___deleter_block_int_ptr__std_reference_wrapper_Count__::deleter(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<std___deleter_block_int_ptr__std_reference_wrapper_Count__>(
                            offset_of_field!(
                                std___deleter_block_int_ptr__std_reference_wrapper_Count__,
                                __base
                            ),
                        ),
                ),
                __a0,
            )
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<std___deleter_block_int_ptr__std_reference_wrapper_Count__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn deleter_virtual(
        this: LvalueRef<std___deleter_block_int_ptr__std_reference_wrapper_Count__>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> AnyPtr {
        std___control_block::deleter_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl std___deleter_block_int_ptr__std_reference_wrapper_Count__ {
    fn delete_virtual(__p: Ptr<std___deleter_block_int_ptr__std_reference_wrapper_Count__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr__std_reference_wrapper_Count__ {
    fn destroy_virtual(
        this: LvalueRef<std___deleter_block_int_ptr__std_reference_wrapper_Count__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___deleter_block_int_ptr__std_reference_wrapper_Count__ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i32>, deleter: LvalueRef<Ptr<Count>>) {
        let deleter = deleter.as_pointer();
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___deleter_block_int_ptr__std_reference_wrapper_Count__::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
        field!(this, deleter_).write((*deleter.upgrade().deref()).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            reference_wrapper_operator_Call_36(
                LvalueRef::bind(field_ptr!(this, deleter_)),
                LvalueRef::bind(field_ptr!(this, pointer_)),
            )
        };
    }
    pub fn deleter(this: LvalueRef<Self>, type_: LvalueRef<Const<std_type_info>>) -> AnyPtr {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let type_ = type_.const_cast();
        return if {
            std_type_info::operator_eq(
                LvalueRef::bind((type_).clone()),
                LvalueRef::bind(
                    ({
                        type_info_of_35(Ptr::<i8>::from_string_literal(
                            b"St17reference_wrapperI5CountE",
                        ))
                    })
                    .const_cast(),
                ),
            )
        } {
            (field_ptr!(this, deleter_)).to_any()
        } else {
            AnyPtr::default()
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___deleter_block_int_ptr__std_reference_wrapper_Count__>>,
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
            &std___deleter_block_int_ptr__std_reference_wrapper_Count__::__VTABLE_0,
        ));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
        field!(this, deleter_).write(field!(_a0, deleter_).cloned());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___deleter_block_int_ptr__std_reference_wrapper_Count__>,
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
            &std___deleter_block_int_ptr__std_reference_wrapper_Count__::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
        field!(this, deleter_).write({ (*_a0.upgrade().deref()).deleter_.clone() });
    }
}
pub fn __destroy_shared_37(
    allocator: LvalueRef<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    mut p: Ptr<Vec<i8>>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let allocator = allocator.as_pointer();
    {
        {
            {
                allocator_traits_destroy_38(LvalueRef::bind((allocator).clone()), (p).clone())
            };
        }
    }
}
pub fn __destroy_shared_39(allocator: LvalueRef<CxxAllocator<i32>>, mut p: Ptr<i32>) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let allocator = allocator.as_pointer();
    {
        {
            {
                allocator_traits_destroy_40(LvalueRef::bind((allocator).clone()), (p).clone())
            };
        }
    }
}
pub fn __construct_shared_41(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut p: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let allocator = allocator.as_pointer();
    let args = args.const_cast();
    {
        {
            allocator_traits_construct_42(
                LvalueRef::bind((allocator).clone()),
                (p).clone(),
                LvalueRef::bind((args).clone()),
            )
        };
    }
}
pub fn __construct_shared_43(allocator: LvalueRef<CxxAllocator<i32>>, mut p: Ptr<i32>) {
    let allocator = allocator.as_pointer();
    {
        {
            allocator_traits_construct_44(LvalueRef::bind((allocator).clone()), (p).clone())
        };
    }
}
impl std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ { pub  fn constructor_2_1(this: Ptr<Self>, _a0: TrueType , allocator: LvalueRef<Const<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, args_2: RvalueRef<i32 >, args_3: RvalueRef<i8 >, ) { let allocator = allocator.const_cast(); let args_2 = args_2.as_pointer(); let args_3 = args_3.as_pointer(); let _a0 : Value<TrueType >  = Rc::new(RefCell::new(_a0)) ;
std___control_block::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::__VTABLE_0)); field!(this, allocator_).write(allocator.read() ); field!(this, pointer_).write(  { allocator_traits_allocate_45 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , 1_usize , ) }   ); field!(this, size_).write(0_usize ); field!(this, capacity_).write(1_usize ); match ::libcc2rs::catch::<()>(&["...", ], ||  {   { allocator_traits_construct_46 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) ,   { std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::get ( LvalueRef::bind(this.clone()) , ) }   , RvalueRef ::bind ( (args_2 ).clone() ) , RvalueRef ::bind ( (args_3 ).clone() ) , ) }   ;
field!(this , size_) .write( 1_usize ) ;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Err(__caught) => { {   { std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
} }
thread_local!(
    static units_47: Value<usize> = Rc::new(RefCell::new(
        (32usize as usize).wrapping_div(32usize as usize),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_
{
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(1)]
    allocator_: Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    #[offset(32)]
    #[byte_size(8)]
    pointer_: Ptr<Vec<i8>>,
    #[offset(40)]
    size_: usize,
    #[offset(48)]
    capacity_: usize,
}
impl std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_>(c"St17__allocated_blockINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE5AllocIS5_ESt18__value_initializeE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_>(offset_of_field!(std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_>(offset_of_field!(std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_>(offset_of_field!(std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_>(offset_of_field!(std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ {  fn delete_virtual(__p: Ptr< std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ {  fn destroy_virtual(this: LvalueRef<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ { pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn get ( this: LvalueRef<Const<Self>> , ) -> Ptr< Vec<i8> > { let this = this.const_cast(); { return   { std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::__address_5_class_std_basic_string_char_ ( field!(this , pointer_).cloned() , ) }   ;
} panic!("ub: non-void function does not return a value") } fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); 'loop_: while   field!(this , size_).read() > 0_usize   { field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
  { __destroy_shared_37 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , ( { std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::get ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( field!(this , size_).read() ) as isize ) , ) }   ;
} ( { allocator_traits_deallocate_48 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , field!(this , pointer_).cloned() , ( field!(this , capacity_).read() ) . wrapping_mul (  1 as usize   ) , ) } ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::__VTABLE_0)); field!(this, allocator_).write(field!(_a0, allocator_).read() ); field!(this, pointer_).write(field!(_a0, pointer_).cloned() ); field!(this, size_).write(field!(_a0, size_).read() ); field!(this, capacity_).write(field!(_a0, capacity_).read() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::__VTABLE_0)); field!(this, allocator_).write({ (*_a0.upgrade().deref()) . allocator_  } ); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); field!(this, size_).write({ (*_a0.upgrade().deref()) . size_  } ); field!(this, capacity_).write({ (*_a0.upgrade().deref()) . capacity_  } ); } fn __address_5_class_std_basic_string_char_ ( mut pointer : Ptr< Vec<i8> > , ) -> Ptr< Vec<i8> > { return pointer ;
} }
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        mut size: usize,
        args: LvalueRef<Const<i32>>,
    ) {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___allocated_block_int__std_allocator_int___std___value_initialize_::__VTABLE_0,
        ));
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        field!(this, pointer_).write({
            allocator_traits_allocate_49(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (size).wrapping_mul(1 as usize),
            )
        });
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(size);
        match ::libcc2rs::catch::<()>(&["..."], || {
            'loop_: while field!(this, size_).read() < size {
                'for_body: {
                    {
                        __construct_shared_41 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , ( { std___allocated_block_int__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( field!(this , size_).read() ) as isize ) , LvalueRef ::bind ( (args ).clone() ) , )
                    };
                }
                field!(this, size_).with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                {
                    std___allocated_block_int__std_allocator_int___std___value_initialize_::clear(
                        LvalueRef::bind(this.clone()),
                    )
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
        mut size: usize,
    ) {
        let allocator = allocator.const_cast();
        std___control_block::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___allocated_block_int__std_allocator_int___std___value_initialize_::__VTABLE_0,
        ));
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        field!(this, pointer_).write({
            allocator_traits_allocate_49(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (size).wrapping_mul(1 as usize),
            )
        });
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(size);
        match ::libcc2rs::catch::<()>(&["..."], || {
            'loop_: while field!(this, size_).read() < size {
                'for_body: {
                    {
                        __construct_shared_43 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , ( { std___allocated_block_int__std_allocator_int___std___value_initialize_::get ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( field!(this , size_).read() ) as isize ) , )
                    };
                }
                field!(this, size_).with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                {
                    std___allocated_block_int__std_allocator_int___std___value_initialize_::clear(
                        LvalueRef::bind(this.clone()),
                    )
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
thread_local!(
    static units_50: Value<usize> = Rc::new(RefCell::new(
        (::std::mem::size_of::<i32>() as usize).wrapping_div(::std::mem::size_of::<i32>() as usize),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
    #[offset(32)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(40)]
    size_: usize,
    #[offset(48)]
    capacity_: usize,
}
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___allocated_block_int__std_allocator_int___std___value_initialize_,
        >(c"St17__allocated_blockIiSaIiESt18__value_initializeE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___allocated_block_int__std_allocator_int___std___value_initialize_>(offset_of_field!(std___allocated_block_int__std_allocator_int___std___value_initialize_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___allocated_block_int__std_allocator_int___std___value_initialize_,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___allocated_block_int__std_allocator_int___std___value_initialize_>(offset_of_field!(std___allocated_block_int__std_allocator_int___std___value_initialize_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___allocated_block_int__std_allocator_int___std___value_initialize_>(offset_of_field!(std___allocated_block_int__std_allocator_int___std___value_initialize_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___allocated_block_int__std_allocator_int___std___value_initialize_::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___allocated_block_int__std_allocator_int___std___value_initialize_>(offset_of_field!(std___allocated_block_int__std_allocator_int___std___value_initialize_, __base))), )
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<std___allocated_block_int__std_allocator_int___std___value_initialize_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    fn delete_virtual(
        __p: Ptr<std___allocated_block_int__std_allocator_int___std___value_initialize_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    fn destroy_virtual(
        this: LvalueRef<std___allocated_block_int__std_allocator_int___std___value_initialize_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___allocated_block_int__std_allocator_int___std___value_initialize_ {
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___allocated_block_int__std_allocator_int___std___value_initialize_::clear(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        {
            return {
                std___allocated_block_int__std_allocator_int___std___value_initialize_::__address_5_int ( field!(this , pointer_).cloned() , )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > 0_usize {
            field!(this, size_).with_mut(|__v| {
                __v.prefix_dec();
            });
            {
                __destroy_shared_39(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    ({
                        std___allocated_block_int__std_allocator_int___std___value_initialize_::get(
                            LvalueRef::bind(this.clone()),
                        )
                    })
                    .offset((field!(this, size_).read()) as isize),
                )
            };
        }
        ({
            allocator_traits_deallocate_51(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                field!(this, pointer_).cloned(),
                (field!(this, capacity_).read()).wrapping_mul(1 as usize),
            )
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___allocated_block_int__std_allocator_int___std___value_initialize_>,
        >,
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
            &std___allocated_block_int__std_allocator_int___std___value_initialize_::__VTABLE_0,
        ));
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
        field!(this, size_).write(field!(_a0, size_).read());
        field!(this, capacity_).write(field!(_a0, capacity_).read());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___allocated_block_int__std_allocator_int___std___value_initialize_>,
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
            &std___allocated_block_int__std_allocator_int___std___value_initialize_::__VTABLE_0,
        ));
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
        field!(this, size_).write({ (*_a0.upgrade().deref()).size_ });
        field!(this, capacity_).write({ (*_a0.upgrade().deref()).capacity_ });
    }
    fn __address_5_int(mut pointer: Ptr<i32>) -> Ptr<i32> {
        return pointer;
    }
}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_int_ {}
impl std_shared_ptr_Thrower_ {}
impl std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
pub fn allocate_shared_52(
    __return: Ptr<
        std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
    allocator: LvalueRef<
        Const<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    >,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i8>,
) {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let mut block : Ptr< std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_ > = { temporary!(__tmp_11: Value<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __p = Ptr::alloc(<std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_  as ZeroInitialization>::zero_init()); std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::constructor_2_1(__p.clone(), TrueType , LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(allocator.read() ))) ), RvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() )) ;
__p } } ;
    std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_17(__return.clone(), TrueType ,   { std___allocated_block_std_basic_string_char__std_char_traits_char___std_allocator_char____Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char_____std___value_initialize_::get ( LvalueRef::bind((block ).clone()) , ) }   , (block ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
    return;
}
pub fn make_shared_53(__return: Ptr<std_shared_ptr_Thrower_>) {
    let mut p: Ptr<Thrower> = {
        let __p = Ptr::alloc(<Thrower as ZeroInitialization>::zero_init());
        Thrower::constructor_1(__p.clone());
        __p
    };
    std_shared_ptr_Thrower_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn make_shared_54(__return: Ptr<std_shared_ptr_int_>, args: RvalueRef<i32>) {
    let args = args.as_pointer();
    let mut p: Ptr<i32> = Ptr::alloc(args.read());
    std_shared_ptr_int_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn __allocate_shared_array_55(
    __return: Ptr<std_shared_ptr_intarrarr_>,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
    args: LvalueRef<Const<i32>>,
) {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    let mut block: Ptr<std___allocated_block_int__std_allocator_int___std___value_initialize_> = {
        temporary!(__tmp_12: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = Ptr::alloc(<std___allocated_block_int__std_allocator_int___std___value_initialize_  as ZeroInitialization>::zero_init());
            std___allocated_block_int__std_allocator_int___std___value_initialize_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_12 = Rc::new(RefCell::new(Default::default()))
                )),
                size,
                LvalueRef::bind((args).clone()),
            );
            __p
        }
    };
    std_shared_ptr_intarrarr_::constructor_17(
        __return.clone(),
        TrueType,
        {
            std___allocated_block_int__std_allocator_int___std___value_initialize_::get(
                LvalueRef::bind((block).clone()),
            )
        },
        (block).map_non_null(|__p| field_ptr!(__p, __base)),
    );
    return;
}
pub fn __allocate_shared_array_56(
    __return: Ptr<std_shared_ptr_intarr3arr_>,
    allocator: LvalueRef<Const<CxxAllocator<()>>>,
    mut size: usize,
) {
    let allocator = allocator.const_cast();
    let mut block: Ptr<std___allocated_block_int__std_allocator_int___std___value_initialize_> = {
        temporary!(__tmp_13: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = Ptr::alloc(<std___allocated_block_int__std_allocator_int___std___value_initialize_  as ZeroInitialization>::zero_init());
            std___allocated_block_int__std_allocator_int___std___value_initialize_::constructor_1_2(
                __p.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_13 = Rc::new(RefCell::new(Default::default()))
                )),
                size,
            );
            __p
        }
    };
    std_shared_ptr_intarr3arr_::constructor_17(
        __return.clone(),
        TrueType,
        {
            std___allocated_block_int__std_allocator_int___std___value_initialize_::get(
                LvalueRef::bind((block).clone()),
            )
        },
        (block).map_non_null(|__p| field_ptr!(__p, __base)),
    );
    return;
}
pub fn make_shared_57(
    __return: Ptr<std_shared_ptr_intarrarr_>,
    mut size: usize,
    value: LvalueRef<Const<i32>>,
) {
    let value = value.const_cast();
    {
        temporary!(__tmp_14: Value<CxxAllocator<()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_14 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            __allocate_shared_array_55(
                __return.clone(),
                LvalueRef::bind(__tmp_14.as_pointer()),
                size,
                LvalueRef::bind((value).clone()),
            )
        }
    };
    return;
}
pub fn make_shared_58(__return: Ptr<std_shared_ptr_intarr3arr_>) {
    {
        temporary!(__tmp_15: Value<CxxAllocator<()> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_15 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            __allocate_shared_array_56(
                __return.clone(),
                LvalueRef::bind(__tmp_15.as_pointer()),
                3 as usize,
            )
        }
    };
    return;
}
pub fn get_deleter_59(p: LvalueRef<Const<std_shared_ptr_int_>>) -> Ptr<Count> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.const_cast();
    let mut block: Ptr<std___control_block> =
        { std_shared_ptr_int_::__block(LvalueRef::bind((p).clone())) };
    return if (block).is_null() {
        Ptr::<Count>::null()
    } else {
        ({
            std___control_block::deleter_virtual(
                LvalueRef::bind((block).clone()),
                LvalueRef::bind(
                    ({ type_info_of_35(Ptr::<i8>::from_string_literal(b"5Count")) }).const_cast(),
                ),
            )
        })
        .reinterpret_cast::<Count>()
    };
}
pub fn get_deleter_60(p: LvalueRef<Const<std_shared_ptr_int_>>) -> Ptr<i32> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.const_cast();
    let mut block: Ptr<std___control_block> =
        { std_shared_ptr_int_::__block(LvalueRef::bind((p).clone())) };
    return if (block).is_null() {
        Ptr::<i32>::null()
    } else {
        ({
            std___control_block::deleter_virtual(
                LvalueRef::bind((block).clone()),
                LvalueRef::bind(
                    ({ type_info_of_35(Ptr::<i8>::from_string_literal(b"i")) }).const_cast(),
                ),
            )
        })
        .reinterpret_cast::<i32>()
    };
}
pub fn swap_61(a: LvalueRef<std_shared_ptr_int_>, b: LvalueRef<std_shared_ptr_int_>) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        std_shared_ptr_int_::swap(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    };
}
pub fn operator_eq_19(
    a: LvalueRef<Const<std_shared_ptr_int_>>,
    b: LvalueRef<Const<std_shared_ptr_int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { { std_shared_ptr_int_::get(LvalueRef::bind((a).clone())) } } == {
        { std_shared_ptr_int_::get(LvalueRef::bind((b).clone())) }
    };
}
pub fn operator_cmp_62(
    a: LvalueRef<Const<std_shared_ptr_int_>>,
    b: LvalueRef<Const<std_shared_ptr_int_>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({ std_shared_ptr_int_::get(LvalueRef::bind((a).clone())) }),
        &({ std_shared_ptr_int_::get(LvalueRef::bind((b).clone())) }),
    ));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_owner_less_std_shared_ptr_int__ {}
impl std_owner_less_std_shared_ptr_int__ {
    pub fn operator_call_1(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_shared_ptr_int_>>,
        b: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return {
            std_shared_ptr_int_::owner_before_36_int(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        };
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_lock {
    #[offset(0)]
    #[byte_size(8)]
    locked_: Ptr<bool>,
}
impl std___cpp2rust_lock {
    pub fn constructor_1(this: Ptr<Self>, locked: LvalueRef<bool>) {
        let locked = locked.as_pointer();
        field!(this, locked_).write((locked).clone());
        'loop_: while ::libcc2rs::atomic_exchange((field!(this, locked_).cloned()).clone(), true) {
            {
                libcc2rs::yield_turn();
                0
            };
        }
    }
}
impl Destructible for std___cpp2rust_lock {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ::libcc2rs::atomic_store((field!(this, locked_).cloned()).clone(), false);
    }
}
pub fn __cpp2rust_shared_ptr_lock_63() -> LvalueRef<bool> {
    return LvalueRef::bind(locked_64.with(|v| v.as_pointer()));
}
pub fn atomic_load_65(__return: Ptr<std_shared_ptr_int_>, mut p: Ptr<std_shared_ptr_int_>) {
    object!(
        lock,
        std___cpp2rust_lock::constructor_1(LvalueRef::bind(
            ({ __cpp2rust_shared_ptr_lock_63() }).as_pointer()
        ))
    );
    std_shared_ptr_int_::constructor_10(__return.clone(), LvalueRef::bind((p).clone()));
    return;
}
thread_local!(
    static locked_64: Value<bool> = Rc::new(RefCell::new(false));
);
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
impl std___cpp2rust_hash_node_std_shared_ptr_int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<std_shared_ptr_int_>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        std_shared_ptr_int_::constructor_10(
            field_ptr!(this, value),
            LvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
impl std___cpp2rust_hash_node_std_shared_ptr_int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<std_shared_ptr_int_>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        std_shared_ptr_int_::constructor_10(
            field_ptr!(this, value),
            LvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
impl std___cpp2rust_hash_node_std_shared_ptr_int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<std_shared_ptr_int_>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        std_shared_ptr_int_::constructor_12(
            field_ptr!(this, value),
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_hash_node_std_shared_ptr_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(16)]
    pub value: std_shared_ptr_int_,
}
impl std___cpp2rust_hash_node_std_shared_ptr_int__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_hash_node_std_shared_ptr_int__>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(field!(_a0, __base).cloned());
        field!(this, code).write(field!(_a0, code).read());
        std_shared_ptr_int_::constructor_10(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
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
        _a0: RvalueRef<std___cpp2rust_hash_node_std_shared_ptr_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        field!(this, code).write({ (*_a0.upgrade().deref()).code });
        std_shared_ptr_int_::constructor_12(
            field_ptr!(this, value),
            RvalueRef::bind(field_ptr!(_a0, value)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
pub fn __cpp2rust_next_bucket_count_66(mut n: usize) -> usize {
    if n < 14_usize {
        return ({
            let __idx0 = (n) as usize;
            small_67.with(|rc| rc.borrow()[__idx0])
        }) as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while count > 0_usize {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_68.with(|rc| rc.borrow()[__idx0])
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
            primes_68.with(|rc| rc.borrow()[__idx0])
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
pub struct std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_shared_ptr_int_>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_shared_ptr_int__>(offset_of_field!(
                    std___cpp2rust_hash_node_std_shared_ptr_int__,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
    type DifferenceType = isize;
    type ValueType = std_shared_ptr_int_;
    type Pointer = Ptr<std_shared_ptr_int_>;
    type Reference = LvalueRef<Const<std_shared_ptr_int_>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
pub fn operator_eq_69(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_shared_ptr_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_shared_ptr_int___true_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_shared_ptr_int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_shared_ptr_int___true_ {
    type DifferenceType = isize;
    type ValueType = std_shared_ptr_int_;
    type Pointer = Ptr<std_shared_ptr_int_>;
    type Reference = LvalueRef<Const<std_shared_ptr_int_>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_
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
    hash_: std_hash_std_shared_ptr_int__,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_shared_ptr_int__,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_shared_ptr_int_>,
}
impl std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<std_shared_ptr_int_> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_shared_ptr_int__ >>, equal: LvalueRef<Const<std_equal_to_std_shared_ptr_int__ >>, allocator: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__insert_all_86_const_class_std_shared_ptr_int__ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , buckets , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_10 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_shared_ptr_int___true_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_shared_ptr_int___true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_41 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_>, Value<bool>) > , value: LvalueRef<Const<std_shared_ptr_int_ >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize =   { std_hash_std_shared_ptr_int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_shared_ptr_int__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_shared_ptr_int__ > =   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__find_97_class_std_shared_ptr_int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_shared_ptr_int__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_shared_ptr_int___true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__new_83_const_class_std_shared_ptr_int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_shared_ptr_int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_16: Value<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_16 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_69 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_16.as_pointer() ) , ) }   ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__new_83_class_std_shared_ptr_int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_shared_ptr_int_ >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_shared_ptr_int__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_shared_ptr_int__>(offset_of_field!(std___cpp2rust_hash_node_std_shared_ptr_int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_shared_ptr_int__>(offset_of_field!(std___cpp2rust_hash_node_std_shared_ptr_int__, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_66 ( n , ) }   ;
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
} ( { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_shared_ptr_int__ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_shared_ptr_int___true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_shared_ptr_int__ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_std_shared_ptr_int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_shared_ptr_int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_shared_ptr_int__ > =   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__find_97_class_std_shared_ptr_int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_shared_ptr_int__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_shared_ptr_int___true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
let __rhs = Ptr::alloc_array((0..( { checked_array_size_70 ( count , ) } ) ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ;
field!(this , buckets_) .write( __rhs ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_shared_ptr_int__>(offset_of_field!(std___cpp2rust_hash_node_std_shared_ptr_int__, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_shared_ptr_int__ > =   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__new_83_class_std_shared_ptr_int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_shared_ptr_int__>(offset_of_field!(std___cpp2rust_hash_node_std_shared_ptr_int__, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_shared_ptr_int__>(offset_of_field!(std___cpp2rust_hash_node_std_shared_ptr_int__, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_83_const_class_std_shared_ptr_int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_shared_ptr_int_ >>, ) -> Ptr< std___cpp2rust_hash_node_std_shared_ptr_int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_83_class_std_shared_ptr_int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_shared_ptr_int_ >, ) -> Ptr< std___cpp2rust_hash_node_std_shared_ptr_int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_83_class_std_shared_ptr_int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_shared_ptr_int_ >, ) -> Ptr< std___cpp2rust_hash_node_std_shared_ptr_int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __insert_all_86_const_class_std_shared_ptr_int__ptr ( this: LvalueRef<Self> , mut first : Ptr< std_shared_ptr_int_ > , mut last : Ptr< std_shared_ptr_int_ > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) } ) ;
'loop_: while  { (first ).clone() } != { (last ).clone() }  { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_shared_ptr_int___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::insert_41 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} ;
first . prefix_inc () ;
} } fn __find_97_class_std_shared_ptr_int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_shared_ptr_int_ >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_shared_ptr_int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_shared_ptr_int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_shared_ptr_int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_shared_ptr_int__>(offset_of_field!(std___cpp2rust_hash_node_std_shared_ptr_int__, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_std_shared_ptr_int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_shared_ptr_int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_67: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_68: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
pub struct std_unordered_set_std_shared_ptr_int___std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_ , }
impl std_unordered_set_std_shared_ptr_int___std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_set_std_shared_ptr_int___std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_set_std_shared_ptr_int___std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_13(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<std_shared_ptr_int_> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_shared_ptr_int__ >>, __a3: LvalueRef<Const<std_equal_to_std_shared_ptr_int__ >>, __a4: LvalueRef<Const<CxxAllocator<std_shared_ptr_int_> >>, ) { let __a0 = __a0.as_pointer(); let __a2 = __a2.const_cast(); let __a3 = __a3.const_cast(); let __a4 = __a4.const_cast(); std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Shape {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Shape_VTable>,
}
pub struct Shape_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Shape>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Shape>),
    pub __destroy: fn(Ptr<Shape>),
    pub sides: fn(LvalueRef<Const<Shape>>) -> i32,
}
impl Shape {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Shape>(c"5Shape"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        sides: |__this| pure_virtual_call(),
    };
    pub fn sides_virtual(this: LvalueRef<Const<Shape>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().sides;
        __f(this)
    }
}
impl Shape {
    fn delete_virtual(__p: Ptr<Shape>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Shape {
    fn destroy_virtual(this: LvalueRef<Shape>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Shape {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Shape>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Square {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Shape,
}
impl Square {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Square>(c"6Square"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Square>(offset_of_field!(Square, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Square>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Square>(offset_of_field!(Square, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Square>(offset_of_field!(Square, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        sides: |__this| {
            Square::sides(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Square>(offset_of_field!(Square, __base)),
            ))
        },
    };
    pub fn sides_virtual(this: LvalueRef<Const<Square>>) -> i32 {
        Shape::sides_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Square {
    fn delete_virtual(__p: Ptr<Square>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Square {
    fn destroy_virtual(this: LvalueRef<Square>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Square {
    pub fn sides(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 4;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Square>>) {
        let _a0 = _a0.const_cast();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Square::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Shape::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Square::__VTABLE_0));
    }
}
impl Destructible for Square {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&Square::__VTABLE_0));
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"~Square")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct Tree_ {
    #[offset(0)]
    pub v: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub l: std_unique_ptr_Tree__std_default_delete_Tree__,
    #[offset(16)]
    #[byte_size(8)]
    pub r: std_unique_ptr_Tree__std_default_delete_Tree__,
    #[offset(24)]
    #[byte_size(16)]
    pub up: std_weak_ptr_Tree_,
}
impl Tree_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(0_i32);
        std_unique_ptr_Tree__std_default_delete_Tree__::construct_1(field_ptr!(this, l));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, l)));
            }
        });
        std_unique_ptr_Tree__std_default_delete_Tree__::construct_1(field_ptr!(this, r));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, r)));
            }
        });
        field!(this, up).write(<std_weak_ptr_Tree_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, up)));
            }
        });
    }
}
impl Destructible for Tree_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~T%d ", field!(this, v).read());
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, up)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, r)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, l)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Count {
    #[offset(0)]
    #[byte_size(8)]
    pub n: Ptr<i32>,
}
impl Count {
    pub fn operator_call_1_int(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        field!(this, n).cloned().with_mut(|__v| {
            __v.prefix_inc();
        });
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        printf!(b"alloc %d\n", n as i32);
        return {
            temporary!(__tmp_17: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_17 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                n,
            )
        };
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<Vec<i8>>, mut n: usize) {
        let this = this.as_pointer();
        printf!(b"free %d\n", n as i32);
        {
            temporary!(__tmp_18: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<Vec<i8>> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_18 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                (p).clone(),
                n,
            )
        };
    }
}
impl Default for Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn default() -> Self {
        { Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct Thrower {}
impl Thrower {
    pub fn constructor_1(this: Ptr<Self>) {
        ::libcc2rs::throw(Ptr::alloc(5), "int", [("i", |__p| Box::new(__p))]);
    }
}
pub fn make_71(__return: Ptr<std_unique_ptr_Shape__std_default_delete_Shape__>) {
    {
        temporary!(__tmp_19: Value<std_unique_ptr_Square__std_default_delete_Square__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_unique_ptr_Shape__std_default_delete_Shape__::constructor_7_2(
            __return.clone(),
            RvalueRef::bind(temporary!(__tmp_19, {
                make_unique_30(__tmp_19.as_pointer())
            })),
        )
    };
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        shapes,
        CxxVector<std_unique_ptr_Shape__std_default_delete_Shape__>,
        |shapes| CxxVector::construct(shapes.clone(), ())
    );
    {
        temporary!(__tmp_20: Value<std_unique_ptr_Shape__std_default_delete_Shape__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (shapes.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_20, { make_71(__tmp_20.as_pointer(),) })).bind_rvalue(),
        )
    };
    CxxVector::emplace_back(
        (shapes.as_pointer()).bind_lvalue(),
        (<RvalueRef<Ptr<Square>>>::bind(
            (Rc::new(RefCell::new({
                let __p = Ptr::alloc(<Square as ZeroInitialization>::zero_init());
                Square::constructor_1(__p.clone());
                __p
            })))
            .as_pointer(),
        ),),
    );
    printf!(b"%d\n", {
        Shape::sides_virtual(LvalueRef::bind({
            std_unique_ptr_Shape__std_default_delete_Shape__::operator_arrow(LvalueRef::bind({
                (*shapes.borrow()).element(1_usize)
            }))
        }))
    });
    {
        temporary!(__tmp_21: Value<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase(
            (shapes.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_21,
                Constructor::construct(
                    __tmp_21.as_pointer(),
                    (
                        (({ Rc::new(RefCell::new((*shapes.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        object!(t, std_unique_ptr_Tree__std_default_delete_Tree__, |t| ({
            make_unique_31(t.clone())
        }));
        field!(
            {
                std_unique_ptr_Tree__std_default_delete_Tree__::operator_arrow(LvalueRef::bind(
                    t.as_pointer(),
                ))
            },
            v
        )
        .write(1);
        {
            std_unique_ptr_Tree__std_default_delete_Tree__::reset(
                LvalueRef::bind(field_ptr!(
                    {
                        std_unique_ptr_Tree__std_default_delete_Tree__::operator_arrow(
                            LvalueRef::bind(t.as_pointer()),
                        )
                    },
                    l
                )),
                {
                    let __p = Ptr::alloc(<Tree_ as ZeroInitialization>::zero_init());
                    {
                        (field_ptr!(__p.clone(), v)).write(2);
                        std_unique_ptr_Tree__std_default_delete_Tree__::constructor_2_2(
                            field_ptr!(__p.clone(), l),
                            Ptr::<()>::null().to_any(),
                        );
                        let _unwind = ::libcc2rs::UnwindGuard::new({
                            let __field = field_ptr!(__p.clone(), l);
                            move || {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(
                                    __field.offset(0),
                                ));
                            }
                        });
                        std_unique_ptr_Tree__std_default_delete_Tree__::constructor_2_2(
                            field_ptr!(__p.clone(), r),
                            Ptr::<()>::null().to_any(),
                        );
                        let _unwind = ::libcc2rs::UnwindGuard::new({
                            let __field = field_ptr!(__p.clone(), r);
                            move || {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(
                                    __field.offset(0),
                                ));
                            }
                        });
                        (field_ptr!(__p.clone(), up)).write(<std_weak_ptr_Tree_>::default());
                        let _unwind = ::libcc2rs::UnwindGuard::new({
                            let __field = field_ptr!(__p.clone(), up);
                            move || {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(
                                    __field.offset(0),
                                ));
                            }
                        });
                    };
                    __p
                },
            )
        };
        {
            temporary!(__tmp_22: Value<std_unique_ptr_Tree__std_default_delete_Tree__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_22, { make_unique_31(__tmp_22.as_pointer(),) });
                assign!(
                    *field_ptr!(
                        {
                            std_unique_ptr_Tree__std_default_delete_Tree__::operator_arrow(
                                LvalueRef::bind(field_ptr!(
                                    {
                                        std_unique_ptr_Tree__std_default_delete_Tree__ :: operator_arrow ( LvalueRef::bind(t .as_pointer() ) , )
                                    },
                                    l
                                )),
                            )
                        },
                        r
                    ) = RvalueRef(__tmp_22)
                )
            }
        };
        field!(  { std_unique_ptr_Tree__std_default_delete_Tree__ :: operator_arrow ( LvalueRef::bind(field_ptr!(  { std_unique_ptr_Tree__std_default_delete_Tree__ :: operator_arrow ( LvalueRef::bind(field_ptr!(  { std_unique_ptr_Tree__std_default_delete_Tree__ :: operator_arrow ( LvalueRef::bind(t .as_pointer() ) , ) }   , l) ) , ) }   , r) ) , ) }   , v) .write( 3 ) ;
        object!(
            moved,
            std_unique_ptr_Tree__std_default_delete_Tree__::constructor_6(RvalueRef::bind(
                field_ptr!(
                    {
                        std_unique_ptr_Tree__std_default_delete_Tree__::operator_arrow(
                            LvalueRef::bind(t.as_pointer()),
                        )
                    },
                    l
                )
            ))
        );
        printf!(
            b"%d %d\n",
            ({
                operator_eq_29(
                    LvalueRef::bind(field_ptr!(
                        {
                            std_unique_ptr_Tree__std_default_delete_Tree__::operator_arrow(
                                LvalueRef::bind(t.as_pointer()),
                            )
                        },
                        l
                    )),
                    Ptr::<()>::null().to_any(),
                )
            }) as i32,
            field!(
                {
                    std_unique_ptr_Tree__std_default_delete_Tree__::operator_arrow(LvalueRef::bind(
                        field_ptr!(
                            {
                                std_unique_ptr_Tree__std_default_delete_Tree__::operator_arrow(
                                    LvalueRef::bind(moved.as_pointer()),
                                )
                            },
                            r
                        ),
                    ))
                },
                v
            )
            .read()
        );
    }
    printf!(b"\n");
    let n: Value<i32> = Rc::new(RefCell::new(0));
    {
        let c: Value<Count> = Rc::new(RefCell::new(Count {
            n: (n.as_pointer()),
        }));
        object!(
            a,
            std_unique_ptr_int__Count_::constructor_4_1(
                Ptr::alloc(1),
                LvalueRef::bind(c.as_pointer())
            )
        );
        object!(
            b,
            std_unique_ptr_int__Count_ref_::constructor_4_1(
                Ptr::alloc(2),
                LvalueRef::bind(c.as_pointer())
            )
        );
        object!(
            s,
            std_shared_ptr_int_::constructor_16_5(RvalueRef::bind(a.as_pointer()))
        );
        object!(
            s2,
            std_shared_ptr_int_::constructor_16_6(RvalueRef::bind(b.as_pointer()))
        );
        printf!(
            b"%d %d %d\n",
            ({ std_shared_ptr_int_::operator_deref(LvalueRef::bind(s.as_pointer()),) })
                .as_pointer()
                .read(),
            ({ std_shared_ptr_int_::operator_deref(LvalueRef::bind(s2.as_pointer()),) })
                .as_pointer()
                .read(),
            !({ std_unique_ptr_int__Count_::to_bool(LvalueRef::bind(a.as_pointer()),) }) as i32
        );
    }
    printf!(b"%d\n", *n.borrow());
    {
        object!(arr,  std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__  , |arr| ( { make_unique_33 ( arr.clone() , 3_usize , ) } ) );
        match ((  { std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ :: operator_index ( LvalueRef::bind(arr .as_pointer() ) , 1_usize , ) }   ).as_pointer() ,) { (__tmp_23,) => { {let __s = (Ptr::<i8 >::from_string_literal(b"one" ) ).to_c_bytes(); __tmp_23.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));} } } ;
        object!(
            ci,
            std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__::constructor_3_1(
                Ptr::alloc_array(Box::<[_]>::from([7, 8,]))
            )
        );
        printf!( b"%s %d %d\n" ,  (  { std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ :: operator_index ( LvalueRef::bind(arr .as_pointer() ) , 1_usize , ) }   ).as_pointer() .decay()  , {   (  ( *(  { std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ :: operator_index ( LvalueRef::bind(arr .as_pointer() ) , 0_usize , ) }   ).as_pointer().upgrade().deref()  ).len() - 1  ) as i32    } ,  (  { std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__ :: operator_index ( LvalueRef::bind(ci .as_pointer() ) , 1_usize , ) }   ).const_cast().read()  );
        {
            std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__::reset ( LvalueRef::bind(arr .as_pointer() ) , Ptr::<()>::null().to_any() , )
        };
        printf!( b"%d\n" ,   ( (   { std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__::get ( LvalueRef::bind(arr .as_pointer() ) , ) }   ).is_null() ) as i32   );
    }
    {
        object!(
            s,
            std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |s| {
                temporary!(__tmp_24: Value<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_25: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_26: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_24 = Rc::new(RefCell::new(<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() )));
                    temporary!(__tmp_25 = Rc::new(RefCell::new(3)));
                    temporary!(__tmp_26 = Rc::new(RefCell::new('x' as i8)));
                    allocate_shared_52(
                        s.clone(),
                        LvalueRef::bind(__tmp_24.as_pointer()),
                        RvalueRef::bind(__tmp_25.as_pointer()),
                        RvalueRef::bind(__tmp_26.as_pointer()),
                    )
                }
            }
        );
        object!(w, std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_4_1(LvalueRef::bind(s .as_pointer() )));
        printf!( b"%s %ld\n" ,  ( { std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow ( LvalueRef::bind(s .as_pointer() ) , ) } ) .decay()  ,   { std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::use_count ( LvalueRef::bind(w .as_pointer() ) , ) }   );
    }
    {
        object!(a, std_shared_ptr_intarrarr_, |a| {
            temporary!(__tmp_27: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_27 = Rc::new(RefCell::new(9)));
                make_shared_57(a.clone(), 4_usize, LvalueRef::bind(__tmp_27.as_pointer()))
            }
        });
        object!(b, std_shared_ptr_intarr3arr_, |b| ({
            make_shared_58(b.clone())
        }));
        printf!(
            b"%d %d\n",
            ({
                std_shared_ptr_intarrarr_::operator_index_32_int(
                    LvalueRef::bind(a.as_pointer()),
                    3_isize,
                )
            })
            .as_pointer()
            .read(),
            ({
                std_shared_ptr_intarr3arr_::operator_index_32_int(
                    LvalueRef::bind(b.as_pointer()),
                    2_isize,
                )
            })
            .as_pointer()
            .read()
        );
    }
    match ::libcc2rs::catch::<()>(&["i"], || {
        {
            temporary!(__tmp_28: Value<std_shared_ptr_Thrower_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_28, { make_shared_53(__tmp_28.as_pointer(),) });
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut e: i32 = __thrown.read();
                printf!(b"caught %d\n", e);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St12bad_weak_ptr"], || {
        let w: Value<std_weak_ptr_int_> = Rc::new(RefCell::new(<std_weak_ptr_int_>::default()));
        let _dtor_w = DestroyGuard::new(&w);
        object!(
            s,
            std_shared_ptr_int_::constructor_14_4(LvalueRef::bind(w.as_pointer()))
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_bad_weak_ptr>>("St12bad_weak_ptr") {
                let e: Ptr<std_bad_weak_ptr> = (__thrown).clone();
                printf!(b"%s\n", {
                    std_bad_weak_ptr::what_virtual(LvalueRef::bind((e).clone()))
                });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(m, std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___::constructor_1());
    object!(k, std_shared_ptr_int_, |k| {
        temporary!(__tmp_29: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_29 = Rc::new(RefCell::new(3)));
            make_shared_54(k.clone(), RvalueRef::bind(__tmp_29.as_pointer()))
        }
    });
    (  { std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( k .as_pointer() ) , ) }   ).as_pointer() .write( 4 ) ;
    object!(
        other,
        std_shared_ptr_int_::constructor_8_3(LvalueRef::bind(k.as_pointer()), Ptr::<i32>::null())
    );
    printf!( b"%d %d\n" ,  (  { std_map_std_shared_ptr_int___int__std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( other .as_pointer() ) , ) }   ).as_pointer().read()  ,   ( { std___cpp2rust_tree_std_shared_ptr_int___std_pair_const_std_shared_ptr_int___int___std___cpp2rust_key_of_map_std_shared_ptr_int___int___std_owner_less_std_shared_ptr_int____std_allocator_std_pair_const_std_shared_ptr_int___int____true_::size ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) as i32   );
    object!(set,  std_unordered_set_std_shared_ptr_int___std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int___  , |set| { temporary!(__tmp_31: Value<Box<[ std_shared_ptr_int_ ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_30: Value<CxxInitializerList<std_shared_ptr_int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_32: Value<std_hash_std_shared_ptr_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_33: Value<std_equal_to_std_shared_ptr_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_34: Value<CxxAllocator<std_shared_ptr_int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_set_std_shared_ptr_int___std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int___::constructor_13(set.clone(), ParameterObject::bind(temporary!(__tmp_30 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_31, { let mut _elements = ::libcc2rs::ElementsGuard::new({ let __first = __tmp_31.as_pointer().decay().offset(0); move |__i| { Destructible::destroy(ReferenceBinding::bind_lvalue(__first.offset(__i))); } }); std_shared_ptr_int_::constructor_10(__tmp_31.as_pointer().decay().offset(0), LvalueRef::bind(k .as_pointer() )) ;
_elements.constructed(); std_shared_ptr_int_::constructor_10(__tmp_31.as_pointer().decay().offset(1), LvalueRef::bind(k .as_pointer() )) ;
_elements.constructed(); std_shared_ptr_int_::constructor_2(__tmp_31.as_pointer().decay().offset(2), Ptr::<()>::null().to_any() ) ;
_elements.constructed(); } ).decay()  , 3) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(<std_hash_std_shared_ptr_int__ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_33 = Rc::new(RefCell::new(<std_equal_to_std_shared_ptr_int__ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_34 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    printf!(
        b"%d %ld\n",
        ({
            std___cpp2rust_hash_table_std_shared_ptr_int___std_shared_ptr_int___std___cpp2rust_key_of_set_std_shared_ptr_int____std_hash_std_shared_ptr_int____std_equal_to_std_shared_ptr_int____std_allocator_std_shared_ptr_int____true_::size ( LvalueRef::bind(field_ptr!(set .as_pointer() , __base) ) , )
        }) as i32,
        { std_shared_ptr_int_::use_count(LvalueRef::bind(k.as_pointer()),) }
    );
    object!(
        d,
        std_shared_ptr_int_::constructor_4_2(
            Ptr::alloc(1),
            Count {
                n: (n.as_pointer()),
            }
        )
    );
    printf!(
        b"%d %d\n",
        ({ field!({ get_deleter_59(LvalueRef::bind(d.as_pointer()),) }, n).cloned() } == {
            n.as_pointer()
        }) as i32,
        (({ get_deleter_60(LvalueRef::bind(d.as_pointer()),) }).is_null()) as i32
    );
    {
        std_shared_ptr_int_::reset(LvalueRef::bind(d.as_pointer()))
    };
    printf!(b"%d\n", *n.borrow());
    object!(x, std_shared_ptr_int_, |x| {
        temporary!(__tmp_35: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_35 = Rc::new(RefCell::new(1)));
            make_shared_54(x.clone(), RvalueRef::bind(__tmp_35.as_pointer()))
        }
    });
    object!(y, std_shared_ptr_int_, |y| {
        temporary!(__tmp_36: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_36 = Rc::new(RefCell::new(2)));
            make_shared_54(y.clone(), RvalueRef::bind(__tmp_36.as_pointer()))
        }
    });
    {
        swap_61(
            LvalueRef::bind(x.as_pointer()),
            LvalueRef::bind(y.as_pointer()),
        )
    };
    printf!(
        b"%d %d %d %d\n",
        ({ std_shared_ptr_int_::operator_deref(LvalueRef::bind(x.as_pointer()),) })
            .as_pointer()
            .read(),
        ({ std_shared_ptr_int_::operator_deref(LvalueRef::bind(y.as_pointer()),) })
            .as_pointer()
            .read(),
        ((libcc2rs::is_lt({
            operator_cmp_62(
                LvalueRef::bind(x.as_pointer()),
                LvalueRef::bind(y.as_pointer()),
            )
        })) || (libcc2rs::is_lt({
            operator_cmp_62(
                LvalueRef::bind(y.as_pointer()),
                LvalueRef::bind(x.as_pointer()),
            )
        }))) as i32,
        (libcc2rs::is_eq({
            operator_cmp_62(
                LvalueRef::bind(x.as_pointer()),
                LvalueRef::bind(x.as_pointer()),
            )
        })) as i32
    );
    object!(z, std_shared_ptr_int_, |z| ({
        atomic_load_65(z.clone(), x.as_pointer())
    }));
    printf!(b"%ld\n", {
        std_shared_ptr_int_::use_count(LvalueRef::bind(z.as_pointer()))
    });
    object!(
        p,
        std_unique_ptr_int__std_default_delete_int__::constructor_2_2(Ptr::<()>::null().to_any())
    );
    {
        temporary!(__tmp_38: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_37, {
                temporary!(__tmp_38 = Rc::new(RefCell::new(3)));
                make_unique_32(
                    __tmp_37.as_pointer(),
                    RvalueRef::bind(__tmp_38.as_pointer()),
                )
            });
            assign!(p = RvalueRef(__tmp_37))
        }
    };
    let mut raw_: Ptr<i32> =
        { std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(p.as_pointer())) };
    printf!(
        b"%d %d\n",
        raw_.read(),
        ({
            std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(p.as_pointer()))
        }) as i32
    );
    raw_.delete();
    if !({ std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(p.as_pointer())) })
    {
        {
            std_unique_ptr_int__std_default_delete_int__::reset(
                LvalueRef::bind(p.as_pointer()),
                Ptr::alloc(Default::default()),
            )
        };
    }
    ({
        std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            p.as_pointer(),
        ))
    })
    .as_pointer()
    .write(6);
    object!(
        q,
        std_unique_ptr_int__std_default_delete_int__::construct_1()
    );
    {
        std_unique_ptr_int__std_default_delete_int__::swap(
            LvalueRef::bind(q.as_pointer()),
            LvalueRef::bind(p.as_pointer()),
        )
    };
    printf!(
        b"%d %d\n",
        ({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                q.as_pointer(),
            ))
        })
        .as_pointer()
        .read(),
        !({
            operator_eq_28(
                LvalueRef::bind(p.as_pointer()),
                LvalueRef::bind(q.as_pointer()),
            )
        }) as i32
    );
    0
}
pub fn throwing_allocator_allocate_72(
    self_: LvalueRef<CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    mut n: usize,
) -> Ptr<std_unique_ptr_Shape__std_default_delete_Shape__> {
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
            throwing___throw_bad_alloc_73()
        };
    }
    return <CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__ > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn throwing_allocator_allocate_74(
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
            throwing___throw_bad_alloc_73()
        };
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_traits_allocate_45(
    allocator: LvalueRef<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    mut size: usize,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.as_pointer();
    return {
        Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___::allocate(
            LvalueRef::bind((allocator).clone()),
            size,
        )
    };
}
pub fn allocator_traits_allocate_49(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut size: usize,
) -> Ptr<i32> {
    let allocator = allocator.as_pointer();
    return { throwing_allocator_allocate_74(LvalueRef::bind((allocator).clone()), size) };
}
pub fn allocator_traits_deallocate_48(
    allocator: LvalueRef<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    mut pointer: Ptr<Vec<i8>>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    {
        Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    };
}
pub fn allocator_traits_deallocate_51(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut pointer: Ptr<i32>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
        ((allocator).clone()).bind_lvalue(),
        (pointer).clone(),
        size,
    );
}
pub fn __allocator_construct_75(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let _a1 = _a1.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn __allocator_construct_76(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
) {
    let _a1 = _a1.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(0_i32);
        __p
    };
}
pub fn __allocator_construct_77(
    mut _a0: i64,
    _a1: LvalueRef<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    mut object: Ptr<Vec<i8>>,
    args_3: RvalueRef<i32>,
    args_4: RvalueRef<i8>,
) {
    let _a1 = _a1.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    {
        temporary!(__tmp_39: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
            {
                temporary!(__tmp_39 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                throwing_basic_string_construct_78(
                    __p.clone(),
                    (args_3.read()) as usize,
                    args_4.read(),
                    LvalueRef::bind(__tmp_39.as_pointer()),
                )
            };
            __p
        }
    };
}
pub fn allocator_traits_construct_42(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let allocator = allocator.as_pointer();
    let args = args.const_cast();
    {
        __allocator_construct_75(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
            LvalueRef::bind((args).clone()),
        )
    };
}
pub fn allocator_traits_construct_44(
    allocator: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
) {
    let allocator = allocator.as_pointer();
    {
        __allocator_construct_76(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    };
}
pub fn allocator_traits_construct_46(
    allocator: LvalueRef<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    mut object: Ptr<Vec<i8>>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i8>,
) {
    let allocator = allocator.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        __allocator_construct_77(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
            RvalueRef::bind((args_2).clone()),
            RvalueRef::bind((args_3).clone()),
        )
    };
}
pub fn __allocator_destroy_79(
    mut _a0: i64,
    _a1: LvalueRef<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    mut object: Ptr<Vec<i8>>,
) {
    let _a1 = _a1.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn __allocator_destroy_80(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
) {
    let _a1 = _a1.as_pointer();
}
pub fn allocator_traits_destroy_38(
    allocator: LvalueRef<Alloc_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    mut object: Ptr<Vec<i8>>,
) {
    let allocator = allocator.as_pointer();
    {
        __allocator_destroy_79(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    };
}
pub fn allocator_traits_destroy_40(allocator: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let allocator = allocator.as_pointer();
    {
        __allocator_destroy_80(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    };
}
pub fn type_info_of_35(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        {
            throwing___throw_bad_typeid_83()
        };
    }
    {
        let mut node: Ptr<Node_81> = (*first_82.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_81 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_82.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_82.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_82.with(Value::clone).borrow(), info));
}
pub fn throwing___throw_length_error_84(mut what: Ptr<i8>) {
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
pub fn throwing___throw_bad_alloc_73() {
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
pub fn throwing___throw_bad_array_new_length_85() {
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
pub fn checked_array_size_34(mut n: usize) -> usize {
    if n > (((-1_i32 as usize) as u64).wrapping_div(32usize as u64) as usize) {
        {
            throwing___throw_bad_array_new_length_85()
        };
    }
    if ((n as u64).wrapping_mul(32usize as u64) >> 47) != 0_u64 {
        {
            throwing___throw_bad_alloc_73()
        };
    }
    return n;
}
pub fn checked_array_size_70(mut n: usize) -> usize {
    if n > (((-1_i32 as usize) as u64).wrapping_div(8usize as u64) as usize) {
        {
            throwing___throw_bad_array_new_length_85()
        };
    }
    if ((n as u64).wrapping_mul(8usize as u64) >> 47) != 0_u64 {
        {
            throwing___throw_bad_alloc_73()
        };
    }
    return n;
}
pub fn throwing___throw_bad_typeid_83() {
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
pub fn reference_wrapper_operator_Call_36(
    wrapper: LvalueRef<Const<Ptr<Count>>>,
    args: LvalueRef<Ptr<i32>>,
) {
    let wrapper = wrapper.const_cast();
    let args = args.as_pointer();
    {
        __invoke_0(
            LvalueRef::bind({ (*wrapper.upgrade().deref()).clone() }),
            LvalueRef::bind((args).clone()),
        )
    };
    return;
}
pub fn check_memory_of_string_86(mut n: usize) {
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i8>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_73()
        };
    }
}
pub fn throwing_basic_string_construct_78(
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
            throwing___throw_length_error_84(Ptr::<i8>::from_string_literal(
                b"basic_string::_M_create",
            ))
        };
    }
    ({ check_memory_of_string_86(n) });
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
pub struct Node_81 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_81>,
}
thread_local!(
    static first_82: Value<Ptr<Node_81>> = Rc::new(RefCell::new(Ptr::<Node_81>::null()));
);
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<Ptr<Square>>,), OrphanRuleMarker>
    for std_unique_ptr_Shape__std_default_delete_Shape__
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<Ptr<Square>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            std_unique_ptr_Shape__std_default_delete_Shape__::constructor_3_1(
                __p.clone(),
                (args.read()).map_non_null(|__p| field_ptr!(__p, __base)),
            );
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_
{
    type IndirectionResult = LvalueRef<(Value<std_shared_ptr_int_>, Value<i32>)>;
    fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<std_shared_ptr_int_>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_shared_ptr_int___true_
{
    type IndirectionResult = LvalueRef<Const<std_shared_ptr_int_>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_shared_ptr_int_>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_shared_ptr_int_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_shared_ptr_int_::constructor_10(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_shared_ptr_int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_shared_ptr_int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_shared_ptr_int___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_shared_ptr_int_::constructor_12(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_Shape__std_default_delete_Shape__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_unique_ptr_Shape__std_default_delete_Shape__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_shared_ptr_int___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_std_shared_ptr_int___true_ {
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
pub struct std_is_array_int_ {}
libcc2rs::foreign_struct!(std_is_array_int_);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_Thrower_ {}
libcc2rs::foreign_struct!(std_is_array_Thrower_);
impl CopyAssignable for std_shared_ptr_Thrower_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Thrower_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Thrower_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Thrower_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_Tree_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Tree_::copy_assign is never defined")
    }
}
impl Destructible for std_shared_ptr_Tree_ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_shared_ptr_Tree_::destroy is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Tree_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Tree_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_intarr3arr_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarr3arr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_intarr3arr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarr3arr_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_intarrarr_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarr_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_intarrarr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_intarrarr_::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Square__std_default_delete_Square__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Square__std_default_delete_Square__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_const_intarrarr__std_default_delete_const_intarrarr__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__Count_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__Count_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_int__Count_ref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__Count_ref_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__std_default_delete_std_basic_string_char__std_char_traits_char___std_allocator_char__arrarr__::move_assign is never defined") } }
impl CopyAssignable for std_weak_ptr_Tree_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Tree_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_Tree_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Tree_::move_assign is never defined")
    }
}
impl CopyAssignable for std_weak_ptr_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_int_::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_weak_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = units_47.with(|_| ());
    let _ = units_50.with(|_| ());
}
