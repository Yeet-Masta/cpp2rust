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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_short_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i16>,
}
impl std_reverse_iterator_short_ptr_ {}
impl IteratorTraits for std_reverse_iterator_short_ptr_ {
    type DifferenceType = isize;
    type ValueType = i16;
    type Pointer = Ptr<i16>;
    type Reference = LvalueRef<i16>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_short_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i16>,
}
impl std_reverse_iterator_const_short_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_short_ptr_ {
    type DifferenceType = isize;
    type ValueType = i16;
    type Pointer = Ptr<i16>;
    type Reference = LvalueRef<Const<i16>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_unsigned_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u8>,
}
impl std_reverse_iterator_unsigned_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_unsigned_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = u8;
    type Pointer = Ptr<u8>;
    type Reference = LvalueRef<u8>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_unsigned_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u8>,
}
impl std_reverse_iterator_const_unsigned_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_unsigned_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = u8;
    type Pointer = Ptr<u8>;
    type Reference = LvalueRef<Const<u8>>;
    type IteratorCategory = RandomAccessIteratorTag;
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
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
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
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_2(
                __p.clone(),
                { *args_1.upgrade().deref() },
                RvalueRef::bind((args_2).clone()),
                RvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args_1).clone()),
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i64>, Value<i64>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_2_4(
                __p.clone(),
                { *args_1.upgrade().deref() },
                RvalueRef::bind((args_2).clone()),
                RvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc(args.read());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return Ptr::alloc(args.read());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_3(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_5(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_11(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            __cpp2rust_new_node_7(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_12(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            __cpp2rust_new_node_8(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_14(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_15(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_16(allocator: LvalueRef<Const<CxxAllocator<i32>>>, mut object: Ptr<i32>) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_17(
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
pub fn __cpp2rust_copied_18(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_19(
    a: LvalueRef<Const<CxxAllocator<i8>>>,
    b: LvalueRef<Const<CxxAllocator<i8>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_20(
    a: LvalueRef<Const<Al_char_>>,
    b: LvalueRef<Const<Al_char_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_21(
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
pub fn __cpp2rust_same_allocator_22(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_23(
    a: LvalueRef<Const<CxxAllocator<i8>>>,
    b: LvalueRef<Const<CxxAllocator<i8>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_24(
    a: LvalueRef<Const<Al_char_>>,
    b: LvalueRef<Const<Al_char_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return {
            __cpp2rust_same_allocator_20(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_25(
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
pub fn __cpp2rust_takes_memory_26(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_27(
    allocator: LvalueRef<CxxAllocator<i8>>,
    other: LvalueRef<CxxAllocator<i8>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_28(allocator: LvalueRef<Al_char_>, other: LvalueRef<Al_char_>) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_29(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_30(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_31(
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
pub fn __cpp2rust_copy_allocator_32(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_33(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_swap_allocators_34(
    a: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    b: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_int_ {}
impl std_equal_to_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } == { b.read() };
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
        return { a.read() } < { b.read() };
    }
}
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut node: Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)> >>, ) { let allocator = allocator.const_cast(); field!(this, __node_).write((node ).clone() ); field!(this, __allocator_).write(Ptr::alloc( Default::default() ) ); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( field!(this , __node_).cloned() ).is_null() ;
} pub fn value ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<i32>, Value<i32>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(field!(this , __node_).cloned() , value) ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} pub fn __release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() ) ;
return node ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_13 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut node: Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)> >>, ) { let allocator = allocator.const_cast(); field!(this, __node_).write((node ).clone() ); field!(this, __allocator_).write(Ptr::alloc( Default::default() ) ); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( field!(this , __node_).cloned() ).is_null() ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} pub fn __release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ) ;
return node ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_14 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
pub fn __cpp2rust_equal_35(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new({
        std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind((a).clone()))
    }));
    let j: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new({
        std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind((b).clone()))
    }));
    'loop_: while {
        temporary!(__tmp_0: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_0 = Rc::new(RefCell::new({
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()))
                }))
            );
            operator_ne_36(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_0.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_1 = Rc::new(RefCell::new({
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                }))
            );
            operator_ne_36(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_1.as_pointer()),
            )
        })
    } {
        if !((({
            std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                i.as_pointer(),
            ))
        })
        .const_cast()
        .read())
            == (({
                std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                    j.as_pointer(),
                ))
            })
            .const_cast()
            .read()))
        {
            return false;
        }
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(j.as_pointer()));
    }
    return {
        temporary!(__tmp_2: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_2 = Rc::new(RefCell::new({
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()))
                }))
            );
            operator_eq_37(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_2.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_3 = Rc::new(RefCell::new({
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                }))
            );
            operator_eq_37(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_3.as_pointer()),
            )
        })
    };
}
pub fn __cpp2rust_less_38(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new({
        std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind((a).clone()))
    }));
    let j: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new({
        std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind((b).clone()))
    }));
    'loop_: while {
        temporary!(__tmp_4: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4 = Rc::new(RefCell::new({
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()))
                }))
            );
            operator_ne_36(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_4.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_5 = Rc::new(RefCell::new({
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                }))
            );
            operator_ne_36(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_5.as_pointer()),
            )
        })
    } {
        if (({
            std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                i.as_pointer(),
            ))
        })
        .const_cast()
        .read())
            < (({
                std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                    j.as_pointer(),
                ))
            })
            .const_cast()
            .read())
        {
            return true;
        }
        if (({
            std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                j.as_pointer(),
            ))
        })
        .const_cast()
        .read())
            < (({
                std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                    i.as_pointer(),
                ))
            })
            .const_cast()
            .read())
        {
            return false;
        }
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(j.as_pointer()));
    }
    return {
        temporary!(__tmp_6: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_6 = Rc::new(RefCell::new({
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()))
                }))
            );
            operator_eq_37(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_6.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_7 = Rc::new(RefCell::new({
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                }))
            );
            operator_ne_36(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_7.as_pointer()),
            )
        })
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
impl std___cpp2rust_deque_iterator_int__false_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<i32>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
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
impl std___cpp2rust_deque_iterator_int__true_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<i32>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_eq_37(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } == { field!(b, __position_).read() };
}
pub fn operator_ne_36(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } != { field!(b, __position_).read() };
}
pub fn operator_ne_39(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } != { field!(b, __position_).read() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_int__std_allocator_int__ {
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
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_deque_int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        {
            __cpp2rust_copied_17(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        };
        {
            std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this.clone()) ,   { std_deque_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
        };
    }
    pub fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_deque_int__std_allocator_int__>) {
        let other = other.as_pointer();
        field!(this, slots_).write(field!(other, slots_).cloned());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, first_).write(field!(other, first_).read());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, allocator_).write(Default::default());
        field!(other, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(other, capacity_).write(0_usize);
        field!(other, first_).write(0_usize);
        field!(other, size_).write(0_usize);
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            std_deque_int__std_allocator_int__::__iterator(LvalueRef::bind(this.clone()), 0_usize)
        };
    }
    pub fn begin_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.const_cast();
        return {
            std_deque_int__std_allocator_int__::__const_iterator(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            std_deque_int__std_allocator_int__::__iterator(
                LvalueRef::bind(this.clone()),
                field!(this, size_).read(),
            )
        };
    }
    pub fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.const_cast();
        return {
            std_deque_int__std_allocator_int__::__const_iterator(
                LvalueRef::bind(this.clone()),
                field!(this, size_).read(),
            )
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            elem!(
                field!(this, slots_).cloned(),
                ((field!(this, first_).read()).wrapping_add(i))
                    & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
            )
            .read(),
        );
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(this.clone()), {
                std_deque_int__std_allocator_int__::__new_63_const_int_ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((value).clone()),
                )
            })
        };
    }
    pub fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(this.clone()), {
                std_deque_int__std_allocator_int__::__new_63_int(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            })
        };
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        {
            std_deque_int__std_allocator_int__::__delete(
                LvalueRef::bind(this.clone()),
                elem!(
                    field!(this, slots_).cloned(),
                    ((field!(this, first_).read()).wrapping_add(field!(this, size_).read()))
                        & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                )
                .read(),
            )
        };
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::__delete(
                LvalueRef::bind(this.clone()),
                elem!(
                    field!(this, slots_).cloned(),
                    field!(this, first_).read()
                        & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                )
                .read(),
            )
        };
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > 0_usize {
            {
                std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this.clone()))
            };
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_16(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        };
    }
    fn __swap(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, slots_)).bind_lvalue(),
            (field_ptr!(other, slots_)).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
    }
    fn __take(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_21(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            {
                std_deque_int__std_allocator_int__::__swap(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                let position: Value<std___cpp2rust_deque_iterator_int__false_> =
                    Rc::new(RefCell::new({
                        std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(
                            (other).clone(),
                        ))
                    }));
                'loop_: while {
                    temporary!(__tmp_8: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_8 = Rc::new(RefCell::new({
                                std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(
                                    (other).clone(),
                                ))
                            }))
                        );
                        operator_ne_39(
                            LvalueRef::bind(position.as_pointer()),
                            LvalueRef::bind(__tmp_8.as_pointer()),
                        )
                    }
                } {
                    'for_body: {
                        {
                            std_deque_int__std_allocator_int__::push_back_46(
                                LvalueRef::bind(this.clone()),
                                RvalueRef::bind(
                                    ({
                                        std___cpp2rust_deque_iterator_int__false_::operator_deref(
                                            LvalueRef::bind(position.as_pointer()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                            )
                        };
                    }
                    std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(
                        position.as_pointer(),
                    ));
                }
            }
            ({ std_deque_int__std_allocator_int__::clear(LvalueRef::bind((other).clone())) });
        }
    }
    fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(this, slots_).cloned(),
                (field!(this, capacity_).read()).wrapping_sub(1_usize),
                (field!(this, first_).read()).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                field!(this, slots_).cloned(),
                (field!(this, capacity_).read()).wrapping_sub(1_usize),
                (field!(this, first_).read()).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, size_).read() < field!(this, capacity_).read() {
            return;
        }
        let mut capacity: usize = if field!(this, capacity_).read() == 0_usize {
            8_usize
        } else {
            (field!(this, capacity_).read()).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<i32>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<i32>::null())
                .collect::<Box<[Ptr<i32>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while i < field!(this, size_).read() {
                'for_body: {
                    elem!(slots, i).write(
                        elem!(
                            field!(this, slots_).cloned(),
                            ((field!(this, first_).read()).wrapping_add(i))
                                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                        )
                        .read(),
                    );
                }
                i.prefix_inc();
            }
        }
        field!(this, slots_).cloned().delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this.clone()))
        };
        elem!(
            field!(this, slots_).cloned(),
            ((field!(this, first_).read()).wrapping_add(field!(this, size_).read()))
                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn assign_15_class_std___cpp2rust_deque_iterator_int__true__0(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_int__true_,
        last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(last));
        let mut assigned: usize = 0_usize;
        'loop_: while (assigned < field!(this, size_).read())
            && ({
                operator_ne_36(
                    LvalueRef::bind(first.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            })
        {
            let __rhs = ({
                std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                    first.as_pointer(),
                ))
            })
            .const_cast()
            .read();
            ({
                std_deque_int__std_allocator_int__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    assigned,
                )
            })
            .as_pointer()
            .write(__rhs);
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        'loop_: while field!(this, size_).read() > assigned {
            {
                std_deque_int__std_allocator_int__::pop_back(LvalueRef::bind(this.clone()))
            };
        }
        ({
            std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this.clone()) , { ( *first.borrow()  ).clone()  } , { ( *last.borrow()  ).clone()  } , )
        });
    }
    fn __new_63_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) -> Ptr<i32> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_element_11(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_63_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> Ptr<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_element_12(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    fn __append_70_class_std___cpp2rust_deque_iterator_int__true_(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_int__true_,
        last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(last));
        'loop_: while {
            operator_ne_36(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                std_deque_int__std_allocator_int__::push_back_45(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_deque_iterator_int__true_::operator_deref(
                                LvalueRef::bind(first.as_pointer()),
                            )
                        })
                        .const_cast(),
                    ),
                )
            };
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
    }
}
impl Destructible for std_deque_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, slots_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_31(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
                };
            }
            ({
                __cpp2rust_copy_allocator_32(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
            {
                std_deque_int__std_allocator_int__::assign_15_class_std___cpp2rust_deque_iterator_int__true__0 ( LvalueRef::bind(this.clone()) ,   { std_deque_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_int__std_allocator_int__>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
            };
            if {
                __cpp2rust_takes_memory_25(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    __cpp2rust_move_allocator_29(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                {
                    std_deque_int__std_allocator_int__::__swap(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_deque_int__std_allocator_int__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_eq_40(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ { std_deque_int__std_allocator_int__::size(LvalueRef::bind((a).clone())) } } == {
        { std_deque_int__std_allocator_int__::size(LvalueRef::bind((b).clone())) }
    }) && ({
        __cpp2rust_equal_35(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_lt_41(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { __cpp2rust_less_38(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
}
pub fn operator_le_42(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ __cpp2rust_less_38(LvalueRef::bind((b).clone()), LvalueRef::bind((a).clone())) });
}
pub fn operator_ge_43(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ __cpp2rust_less_38(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct __mbstate_t {
    #[offset(0)]
    pub __count: i32,
    #[offset(4)]
    pub __value: u32,
}
pub fn getwc_44(mut file: Ptr<CFile>) -> u32 {
    return libcc2rs::c_fgetwc((file).clone());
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_fpos___mbstate_t_ {
    #[offset(0)]
    offset_: i64,
    #[offset(8)]
    #[byte_size(8)]
    state_: __mbstate_t,
}
impl std_fpos___mbstate_t_ {
    pub fn constructor_2(this: Ptr<Self>, mut offset: i64) {
        field!(this, offset_).write(offset);
        field!(this, state_).write(<__mbstate_t>::default());
    }
    pub fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, offset_).read();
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_cast>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
}
pub fn __ostream_insert_45(
    out: LvalueRef<std_basic_ostream_char__Tr_>,
    mut chars: Ptr<i8>,
    mut n: isize,
) -> LvalueRef<std_basic_ostream_char__Tr_> {
    let out = out.as_pointer();
    return LvalueRef::bind(
        ({ std_basic_ostream_char__Tr_::__put_text(LvalueRef::bind((out).clone()), chars, n) })
            .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_int_ {}
impl std_hash_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = this.const_cast();
        return value as usize;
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char__Tr_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__Tr_ {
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
pub struct std_basic_string_view_short__std_char_traits_short__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i16>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_short__std_char_traits_short__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_unsigned_char__std_char_traits_unsigned_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_unsigned_char__std_char_traits_unsigned_char__ {}
pub fn operator_shl_52(
    out: LvalueRef<std_basic_ostream_char__Tr_>,
    chars: std_basic_string_view_char__Tr_,
) -> LvalueRef<std_basic_ostream_char__Tr_> {
    let out = out.as_pointer();
    let chars: Value<std_basic_string_view_char__Tr_> = Rc::new(RefCell::new(chars));
    {
        return LvalueRef::bind(
            ({
                __ostream_insert_45(
                    LvalueRef::bind((out).clone()),
                    { std_basic_string_view_char__Tr_::data(LvalueRef::bind(chars.as_pointer())) },
                    ({ std_basic_string_view_char__Tr_::size(LvalueRef::bind(chars.as_pointer())) })
                        as isize,
                )
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn operator_shl_53(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    chars: std_basic_string_view_char__std_char_traits_char__,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_pointer();
    let chars: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(chars));
    {
        return LvalueRef::bind({
            temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_9 = Rc::new(RefCell::new({
                        let mut __tmp_10 = {
                            {
                                std_basic_string_view_char__std_char_traits_char__::data(
                                    LvalueRef::bind(chars.as_pointer()),
                                )
                            }
                        };
                        let mut __tmp_11 = {
                            {
                                std_basic_string_view_char__std_char_traits_char__::size(
                                    LvalueRef::bind(chars.as_pointer()),
                                )
                            }
                        };
                        let mut __v = Vec::with_capacity((__tmp_11) + 1);
                        (__tmp_10).with_slice(__tmp_11, |__s| __v.extend_from_slice(__s));
                        __v.push(0);
                        __v
                    }))
                );
                operator_shl_54(
                    LvalueRef::bind((out).clone()),
                    LvalueRef::bind(__tmp_9.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    panic!("ub: non-void function does not return a value")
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
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_12_2(
        this: Ptr<Self>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_wchar_t_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
thread_local!(
    pub static npos_55: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub type anon_56 = usize;
pub const anon_56___local: anon_56 = 3;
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
    pub fn constructor_11(
        this: Ptr<Self>,
        mut n: usize,
        mut c: i32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this.clone()),
                n,
                c,
            )
        };
    }
    pub fn operator_assign_19(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_75 ( LvalueRef::bind(this.clone()) , chars , ) }   ).as_pointer() ) ;
    }
    pub fn begin_24(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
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
        return if field!(this, capacity_).read() > (anon_56___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_56___local as usize
        };
    }
    pub fn operator_index_48(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                    LvalueRef::bind(this.clone()),
                )
            })
            .offset((pos) as isize),
        );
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
    pub fn assign_74(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this.clone()) , 0_usize , field!(this , size_).read() , chars , n , ) }   ).as_pointer() ) ;
    }
    pub fn assign_75(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this.clone()) , (chars ).clone() ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , ) }   , ) }   ).as_pointer() ) ;
    }
    pub fn insert_82(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::insert"),
            )
        };
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this.clone()) , pos , 0_usize , chars , n , ) }   ).as_pointer() ) ;
    }
    pub fn insert_84(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_82 ( LvalueRef::bind(this.clone()) , pos ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer() ) ;
    }
    pub fn insert_86(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_13: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_12: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (  { let __object = this.clone(); temporary!(__tmp_12, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(__tmp_12.as_pointer(), n , c , LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_84 ( LvalueRef::bind(__object) , pos , LvalueRef ::bind ( __tmp_12.as_pointer() ) , ) }   ).as_pointer()
        });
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
    fn __length(mut chars: Ptr<i32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_14 = Rc::new(RefCell::new(0_i32)));
                char_traits_eq_57(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_14.as_pointer()),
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
        })) && (n > (anon_56___local as usize))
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
    pub fn append_61_const_wchar_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) ,   first .read()   , )
                };
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) }   ).as_pointer() ) ;
    }
    pub fn insert_87_wchar_t_ptr_0(
        this: LvalueRef<Self>,
        mut position: Ptr<i32>,
        mut c: i32,
    ) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut pos: usize = (((position).clone()
            - ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this.clone()) , )
            })) as i64) as usize;
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_86(
                LvalueRef::bind(this.clone()),
                pos,
                1_usize,
                c,
            )
        };
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((pos) as isize);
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
thread_local!(
    pub static npos_58: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub type anon_59 = usize;
pub const anon_59___local: anon_59 = 7;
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
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u16>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_59___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_59___local as usize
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
    fn __length(mut chars: Ptr<u16>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_15: Value<u16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_15 = Rc::new(RefCell::new(0_u16)));
                char_traits_eq_60(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_15.as_pointer()),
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
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_u16);
        }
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
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            std::process::abort();
        }
        return if (   n < ( 2_usize ) . wrapping_mul (   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )   ) && (   n > ( anon_59___local as usize )   ) { ( 2_usize ) . wrapping_mul (   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   ) } else { n } ;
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
impl std_basic_string_char__Tr__std_allocator_char__ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
        allocator: LvalueRef<Const<CxxAllocator<i8>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char__Tr__std_allocator_char__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_char__Tr__std_allocator_char__::append_61_char_ptr_void(
                LvalueRef::bind(this.clone()),
                (first).clone(),
                (last).clone(),
            )
        };
    }
}
thread_local!(
    pub static npos_61: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_add_62(
    __return: Ptr<std_basic_string_char__Tr__std_allocator_char__>,
    a: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    b: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        std_basic_string_char__Tr__std_allocator_char__::__concat(
            __return.clone(),
            {
                std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                    (a).clone(),
                ))
            },
            field!(a, size_).read(),
            {
                std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                    (b).clone(),
                ))
            },
            field!(b, size_).read(),
        )
    };
    return;
}
pub fn operator_add_63(
    __return: Ptr<std_basic_string_char__Tr__std_allocator_char__>,
    a: i8,
    b: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
) {
    let b = b.const_cast();
    let a: Value<i8> = Rc::new(RefCell::new(a));
    {
        std_basic_string_char__Tr__std_allocator_char__::__concat(
            __return.clone(),
            a.as_pointer(),
            1_usize,
            {
                std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                    (b).clone(),
                ))
            },
            field!(b, size_).read(),
        )
    };
    return;
}
pub fn operator_add_64(
    __return: Ptr<std_basic_string_char__Tr__std_allocator_char__>,
    a: RvalueRef<std_basic_string_char__Tr__std_allocator_char__>,
    mut b: Ptr<i8>,
) {
    let a = a.as_pointer();
    std_basic_string_char__Tr__std_allocator_char__::constructor_4(
        __return.clone(),
        RvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::append_57(
                    LvalueRef::bind((a).clone()),
                    (b).clone(),
                )
            })
            .as_pointer(),
        ),
    );
    return;
}
pub fn operator_add_65(
    __return: Ptr<std_basic_string_char__Tr__std_allocator_char__>,
    a: RvalueRef<std_basic_string_char__Tr__std_allocator_char__>,
    mut b: i8,
) {
    let a = a.as_pointer();
    std_basic_string_char__Tr__std_allocator_char__::constructor_4(
        __return.clone(),
        RvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::append_60(
                    LvalueRef::bind((a).clone()),
                    1_usize,
                    b,
                )
            })
            .as_pointer(),
        ),
    );
    return;
}
pub fn operator_eq_66(
    a: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    b: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ field!(a, size_).read() } == { field!(b, size_).read() })
        && (({
            std_basic_string_char__Tr__std_allocator_char__::compare_147(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        }) == 0);
}
pub fn operator_lt_67(
    a: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    mut b: Ptr<i8>,
) -> bool {
    let a = a.const_cast();
    return ({
        std_basic_string_char__Tr__std_allocator_char__::compare_148(
            LvalueRef::bind((a).clone()),
            b,
        )
    }) < 0;
}
pub fn operator_shl_68(
    os: LvalueRef<std_basic_ostream_char__Tr_>,
    s: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
) -> LvalueRef<std_basic_ostream_char__Tr_> {
    let os = os.as_pointer();
    let s = s.const_cast();
    return LvalueRef::bind(
        ({
            operator_shl_52(LvalueRef::bind((os).clone()), {
                std_basic_string_char__Tr__std_allocator_char__::to_std_basic_string_view_char__Tr_(
                    LvalueRef::bind((s).clone()),
                )
            })
        })
        .as_pointer(),
    );
}
pub fn operator_shr_69(
    is: LvalueRef<std_basic_istream_char__Tr_>,
    s: LvalueRef<std_basic_string_char__Tr__std_allocator_char__>,
) -> LvalueRef<std_basic_istream_char__Tr_> {
    let is = is.as_pointer();
    let s = s.as_pointer();
    {
        object!(
            sentry,
            std_basic_istream_char__Tr__sentry::constructor_1(LvalueRef::bind((is).clone()), false)
        );
        if { std_basic_istream_char__Tr__sentry::to_bool(LvalueRef::bind(sentry.as_pointer())) } {
            {
                std_basic_string_char__Tr__std_allocator_char__::clear(LvalueRef::bind((s).clone()))
            };
            let facet: Ptr<std_ctype_char_> = {
                temporary!(__tmp_16: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(__tmp_16, {
                        std_ios_base::getloc(
                            LvalueRef::bind(field_ptr!(field!(is, __vbase_ptr).cloned(), __base)),
                            __tmp_16.as_pointer(),
                        )
                    });
                    use_facet_70(LvalueRef::bind(__tmp_16.as_pointer()))
                })
                .const_cast()
            };
            let mut limit: usize = if ({
                std_ios_base::width_11(LvalueRef::bind(field_ptr!(
                    field!(is, __vbase_ptr).cloned(),
                    __base
                )))
            }) > 0_isize
            {
                ({
                    std_ios_base::width_11(LvalueRef::bind(field_ptr!(
                        field!(is, __vbase_ptr).cloned(),
                        __base
                    )))
                }) as usize
            } else {
                18446744073709551615 as usize
            };
            let next: Value<i32> = Rc::new(RefCell::new({
                std_basic_streambuf_char__Tr_::sgetc(LvalueRef::bind({
                    std_basic_ios_char__Tr_::rdbuf_16(LvalueRef::bind(
                        field!(is, __vbase_ptr).cloned(),
                    ))
                }))
            }));
            'loop_: while {
                temporary!(__tmp_17: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    {
                        std_basic_string_char__Tr__std_allocator_char__::size(LvalueRef::bind(
                            (s).clone(),
                        ))
                    }
                } < { limit })
                    && (!({
                        temporary!(
                            __tmp_17 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32))
                        );
                        char_traits_eq_int_type_72(
                            LvalueRef::bind(next.as_pointer()),
                            LvalueRef::bind(__tmp_17.as_pointer()),
                        )
                    }))
                    && (!({
                        std_ctype_char_::is_2(
                            LvalueRef::bind((facet).clone()),
                            8192 as u16,
                            ({ char_traits_to_char_type_73(LvalueRef::bind(next.as_pointer())) })
                                as i8,
                        )
                    }))
            } {
                {
                    std_basic_string_char__Tr__std_allocator_char__::push_back(
                        LvalueRef::bind((s).clone()),
                        ({ char_traits_to_char_type_73(LvalueRef::bind(next.as_pointer())) }) as i8,
                    )
                };
                let __rhs = {
                    std_basic_streambuf_char__Tr_::snextc(LvalueRef::bind({
                        std_basic_ios_char__Tr_::rdbuf_16(LvalueRef::bind(
                            field!(is, __vbase_ptr).cloned(),
                        ))
                    }))
                };
                (*next.borrow_mut()) = __rhs;
            }
            ({
                std_ios_base::width_12(
                    LvalueRef::bind(field_ptr!(field!(is, __vbase_ptr).cloned(), __base)),
                    0_isize,
                )
            });
            let mut at_end: bool = {
                temporary!(__tmp_18: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    {
                        std_basic_string_char__Tr__std_allocator_char__::size(LvalueRef::bind(
                            (s).clone(),
                        ))
                    }
                } < { limit })
                    && ({
                        temporary!(
                            __tmp_18 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32))
                        );
                        char_traits_eq_int_type_72(
                            LvalueRef::bind(next.as_pointer()),
                            LvalueRef::bind(__tmp_18.as_pointer()),
                        )
                    })
            };
            if (at_end)
                && ({
                    std_basic_string_char__Tr__std_allocator_char__::empty(LvalueRef::bind(
                        (s).clone(),
                    ))
                })
            {
                {
                    std_basic_ios_char__Tr_::setstate(
                        LvalueRef::bind(field!(is, __vbase_ptr).cloned()),
                        { operator_bitor_74(2 as std__Ios_Iostate, 4 as std__Ios_Iostate) },
                    )
                };
            } else if (at_end)
                || ({
                    std_basic_string_char__Tr__std_allocator_char__::empty(LvalueRef::bind(
                        (s).clone(),
                    ))
                })
            {
                {
                    std_basic_ios_char__Tr_::setstate(
                        LvalueRef::bind(field!(is, __vbase_ptr).cloned()),
                        if at_end {
                            eofbit_75.with(|rc| *rc.borrow())
                        } else {
                            failbit_76.with(|rc| *rc.borrow())
                        },
                    )
                };
            }
        }
    }
    return LvalueRef::bind((is).clone());
}
pub fn getline_77(
    is: LvalueRef<std_basic_istream_char__Tr_>,
    s: LvalueRef<std_basic_string_char__Tr__std_allocator_char__>,
    mut delimiter: i8,
) -> LvalueRef<std_basic_istream_char__Tr_> {
    let is = is.as_pointer();
    let s = s.as_pointer();
    {
        object!(
            sentry,
            std_basic_istream_char__Tr__sentry::constructor_1(LvalueRef::bind((is).clone()), true)
        );
        if { std_basic_istream_char__Tr__sentry::to_bool(LvalueRef::bind(sentry.as_pointer())) } {
            {
                std_basic_string_char__Tr__std_allocator_char__::clear(LvalueRef::bind((s).clone()))
            };
            let next: Value<i32> = Rc::new(RefCell::new({
                std_basic_streambuf_char__Tr_::sbumpc(LvalueRef::bind({
                    std_basic_ios_char__Tr_::rdbuf_16(LvalueRef::bind(
                        field!(is, __vbase_ptr).cloned(),
                    ))
                }))
            }));
            'loop_: while {
                temporary!(__tmp_19: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                (!({
                    temporary!(__tmp_19 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32)));
                    char_traits_eq_int_type_72(
                        LvalueRef::bind(next.as_pointer()),
                        LvalueRef::bind(__tmp_19.as_pointer()),
                    )
                })) && (!({
                    Tr::eq(
                        ({ char_traits_to_char_type_73(LvalueRef::bind(next.as_pointer())) }) as i8,
                        delimiter,
                    )
                }))
            } {
                {
                    std_basic_string_char__Tr__std_allocator_char__::push_back(
                        LvalueRef::bind((s).clone()),
                        ({ char_traits_to_char_type_73(LvalueRef::bind(next.as_pointer())) }) as i8,
                    )
                };
                let __rhs = {
                    std_basic_streambuf_char__Tr_::sbumpc(LvalueRef::bind({
                        std_basic_ios_char__Tr_::rdbuf_16(LvalueRef::bind(
                            field!(is, __vbase_ptr).cloned(),
                        ))
                    }))
                };
                (*next.borrow_mut()) = __rhs;
            }
            if {
                temporary!(__tmp_20: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_20 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32)));
                    char_traits_eq_int_type_72(
                        LvalueRef::bind(next.as_pointer()),
                        LvalueRef::bind(__tmp_20.as_pointer()),
                    )
                }
            } {
                {
                    std_basic_ios_char__Tr_::setstate(
                        LvalueRef::bind(field!(is, __vbase_ptr).cloned()),
                        if {
                            std_basic_string_char__Tr__std_allocator_char__::empty(LvalueRef::bind(
                                (s).clone(),
                            ))
                        } {
                            { operator_bitor_74(2 as std__Ios_Iostate, 4 as std__Ios_Iostate) }
                        } else {
                            2 as std__Ios_Iostate
                        },
                    )
                };
            }
        }
    }
    return LvalueRef::bind((is).clone());
}
pub fn getline_78(
    is: LvalueRef<std_basic_istream_char__Tr_>,
    s: LvalueRef<std_basic_string_char__Tr__std_allocator_char__>,
) -> LvalueRef<std_basic_istream_char__Tr_> {
    let is = is.as_pointer();
    let s = s.as_pointer();
    return LvalueRef::bind(
        ({
            getline_77(
                LvalueRef::bind((is).clone()),
                LvalueRef::bind((s).clone()),
                '\n' as i8,
            )
        })
        .as_pointer(),
    );
}
pub type anon_79 = usize;
pub const anon_79___local: anon_79 = 15;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char__Tr__std_allocator_char__ {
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
    allocator_: CxxAllocator<i8>,
}
impl std_basic_string_char__Tr__std_allocator_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i8>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<std_basic_string_char__Tr__std_allocator_char__>,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(Default::default());
        {
            std_basic_string_char__Tr__std_allocator_char__::__release(LvalueRef::bind(
                (other).clone(),
            ))
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i8>,
        allocator: LvalueRef<Const<CxxAllocator<i8>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char__Tr__std_allocator_char__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_char__Tr__std_allocator_char__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                { std_basic_string_char__Tr__std_allocator_char__::__length((chars).clone()) },
            )
        };
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        mut n: usize,
        mut c: i8,
        allocator: LvalueRef<Const<CxxAllocator<i8>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char__Tr__std_allocator_char__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_char__Tr__std_allocator_char__::append_60(
                LvalueRef::bind(this.clone()),
                n,
                c,
            )
        };
    }
    pub fn to_std_basic_string_view_char__Tr_(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__Tr_ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char__Tr_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__Tr_::constructor_3(
                __v.as_pointer(),
                {
                    std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                        this.clone(),
                    ))
                },
                field!(this, size_).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_24(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return {
            std_basic_string_char__Tr__std_allocator_char__::__data(LvalueRef::bind(this.clone()))
        };
    }
    pub fn end_26(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return ({
            std_basic_string_char__Tr__std_allocator_char__::__data(LvalueRef::bind(this.clone()))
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
            .wrapping_div(::std::mem::size_of::<i8>() as u64) as u64)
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
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, size_).read() == 0_usize;
    }
    pub fn reserve_44(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        if n > field!(this, capacity_).read() {
            {
                std_basic_string_char__Tr__std_allocator_char__::__reallocate(
                    LvalueRef::bind(this.clone()),
                    n,
                )
            };
        }
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char__Tr__std_allocator_char__::__set_size(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<i8> = {
                std_basic_string_char__Tr__std_allocator_char__::__grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
            {
                std_basic_string_char__Tr__std_allocator_char__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
            {
                std_basic_string_char__Tr__std_allocator_char__::__deallocate(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                    old_capacity,
                )
            };
        } else {
            {
                std_basic_string_char__Tr__std_allocator_char__::__copy(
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
                std_basic_string_char__Tr__std_allocator_char__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_57(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::append_56(
                    LvalueRef::bind(this.clone()),
                    (chars).clone(),
                    { std_basic_string_char__Tr__std_allocator_char__::__length((chars).clone()) },
                )
            })
            .as_pointer(),
        );
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::append_56(
                    LvalueRef::bind(this.clone()),
                    {
                        std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                            (other).clone(),
                        ))
                    },
                    field!(other, size_).read(),
                )
            })
            .as_pointer(),
        );
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i8,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_char__Tr__std_allocator_char__::__reallocate(
                    LvalueRef::bind(this.clone()),
                    {
                        std_basic_string_char__Tr__std_allocator_char__::__next_capacity(
                            LvalueRef::bind(this.clone()),
                            (field!(this, size_).read()).wrapping_add(n),
                        )
                    },
                )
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
                std_basic_string_char__Tr__std_allocator_char__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_65(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::append_58(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: i8) {
        let this = this.as_pointer();
        {
            std_basic_string_char__Tr__std_allocator_char__::append_60(
                LvalueRef::bind(this.clone()),
                1_usize,
                c,
            )
        };
    }
    pub fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_string_char__Tr__std_allocator_char__>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            if {
                __cpp2rust_takes_memory_23(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_basic_string_char__Tr__std_allocator_char__::__deallocate(
                        LvalueRef::bind(this.clone()),
                        field!(this, data_).cloned(),
                        field!(this, capacity_).read(),
                    )
                };
                {
                    std_basic_string_char__Tr__std_allocator_char__::__release(LvalueRef::bind(
                        this.clone(),
                    ))
                };
                {
                    __cpp2rust_move_allocator_27(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                {
                    std_basic_string_char__Tr__std_allocator_char__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_basic_string_char__Tr__std_allocator_char__::assign_74(
                        LvalueRef::bind(this.clone()),
                        {
                            std_basic_string_char__Tr__std_allocator_char__::data_114(
                                LvalueRef::bind((other).clone()),
                            )
                        },
                        field!(other, size_).read(),
                    )
                };
                {
                    std_basic_string_char__Tr__std_allocator_char__::clear(LvalueRef::bind(
                        (other).clone(),
                    ))
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_74(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::replace_96(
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
    pub fn insert_82(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        {
            std_basic_string_char__Tr__std_allocator_char__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::insert"),
            )
        };
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::replace_96(
                    LvalueRef::bind(this.clone()),
                    pos,
                    0_usize,
                    chars,
                    n,
                )
            })
            .as_pointer(),
        );
    }
    pub fn insert_83(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::insert_82(
                    LvalueRef::bind(this.clone()),
                    pos,
                    (chars).clone(),
                    { std_basic_string_char__Tr__std_allocator_char__::__length((chars).clone()) },
                )
            })
            .as_pointer(),
        );
    }
    pub fn insert_84(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::insert_82(
                    LvalueRef::bind(this.clone()),
                    pos,
                    {
                        std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                            (other).clone(),
                        ))
                    },
                    field!(other, size_).read(),
                )
            })
            .as_pointer(),
        );
    }
    pub fn insert_86(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c: i8,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_22: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_21: Value<std_basic_string_char__Tr__std_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let __object = this.clone();
                temporary!(
                    __tmp_21,
                    std_basic_string_char__Tr__std_allocator_char__::constructor_11(
                        __tmp_21.as_pointer(),
                        n,
                        c,
                        LvalueRef::bind(temporary!(
                            __tmp_22 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                        ))
                    )
                );
                std_basic_string_char__Tr__std_allocator_char__::insert_84(
                    LvalueRef::bind(__object),
                    pos,
                    LvalueRef::bind(__tmp_21.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        {
            std_basic_string_char__Tr__std_allocator_char__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::erase"),
            )
        };
        n = {
            std_basic_string_char__Tr__std_allocator_char__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if n != 0_usize {
            {
                std_basic_string_char__Tr__std_allocator_char__::__copy(
                    field!(this, data_).cloned().offset((pos) as isize),
                    field!(this, data_)
                        .cloned()
                        .offset((pos) as isize)
                        .offset((n) as isize),
                    ((field!(this, size_).read()).wrapping_sub(pos)).wrapping_sub(n),
                )
            };
            {
                std_basic_string_char__Tr__std_allocator_char__::__set_size(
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
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        {
            std_basic_string_char__Tr__std_allocator_char__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::replace"),
            )
        };
        n = {
            std_basic_string_char__Tr__std_allocator_char__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if chars_n == 0_usize {
            return LvalueRef::bind(
                ({
                    std_basic_string_char__Tr__std_allocator_char__::erase(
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
                std_basic_string_char__Tr__std_allocator_char__::__next_capacity(
                    LvalueRef::bind(this.clone()),
                    size,
                )
            }
        } else {
            field!(this, capacity_).read()
        };
        let mut replaced: Ptr<i8> = {
            std_basic_string_char__Tr__std_allocator_char__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::__copy(
                (replaced).clone(),
                {
                    std_basic_string_char__Tr__std_allocator_char__::data_114(LvalueRef::bind(
                        this.clone(),
                    ))
                },
                pos,
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::__copy(
                replaced.offset((pos) as isize),
                (chars).clone(),
                chars_n,
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::__copy(
                replaced.offset((pos) as isize).offset((chars_n) as isize),
                ({
                    std_basic_string_char__Tr__std_allocator_char__::data_114(LvalueRef::bind(
                        this.clone(),
                    ))
                })
                .offset((pos) as isize)
                .offset((n) as isize),
                ((field!(this, size_).read()).wrapping_sub(pos)).wrapping_sub(n),
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        {
            std_basic_string_char__Tr__std_allocator_char__::__set_size(
                LvalueRef::bind(this.clone()),
                size,
            )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_97(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::replace_96(
                    LvalueRef::bind(this.clone()),
                    pos,
                    n,
                    (chars).clone(),
                    { std_basic_string_char__Tr__std_allocator_char__::__length((chars).clone()) },
                )
            })
            .as_pointer(),
        );
    }
    pub fn replace_98(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        other: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::replace_96(
                    LvalueRef::bind(this.clone()),
                    pos,
                    n,
                    {
                        std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                            (other).clone(),
                        ))
                    },
                    field!(other, size_).read(),
                )
            })
            .as_pointer(),
        );
    }
    pub fn replace_100(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c_n: usize,
        mut c: i8,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_24: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_23: Value<std_basic_string_char__Tr__std_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let __object = this.clone();
                temporary!(
                    __tmp_23,
                    std_basic_string_char__Tr__std_allocator_char__::constructor_11(
                        __tmp_23.as_pointer(),
                        c_n,
                        c,
                        LvalueRef::bind(temporary!(
                            __tmp_24 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                        ))
                    )
                );
                std_basic_string_char__Tr__std_allocator_char__::replace_98(
                    LvalueRef::bind(__object),
                    pos,
                    n,
                    LvalueRef::bind(__tmp_23.as_pointer()),
                )
            })
            .as_pointer()
        });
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
            std_basic_string_char__Tr__std_allocator_char__::__data(LvalueRef::bind(this.clone()))
        };
    }
    pub fn get_allocator(this: LvalueRef<Const<Self>>, __return: Ptr<CxxAllocator<i8>>) {
        let this = this.const_cast();
        __return.write(Default::default());
        return;
    }
    pub fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    ) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_basic_string_char__Tr__std_allocator_char__::__compare(
                {
                    std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                        this.clone(),
                    ))
                },
                field!(this, size_).read(),
                {
                    std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                        (other).clone(),
                    ))
                },
                field!(other, size_).read(),
            )
        };
    }
    pub fn compare_148(this: LvalueRef<Const<Self>>, mut chars: Ptr<i8>) -> i32 {
        let this = this.const_cast();
        return {
            std_basic_string_char__Tr__std_allocator_char__::__compare(
                {
                    std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                        this.clone(),
                    ))
                },
                field!(this, size_).read(),
                (chars).clone(),
                { std_basic_string_char__Tr__std_allocator_char__::__length((chars).clone()) },
            )
        };
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while !({ Tr::eq(elem!(chars, n).read(), 0_i8) }) {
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
                        char_traits_lt_80(
                            LvalueRef::bind(a.offset((i) as isize)),
                            LvalueRef::bind(b.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_80(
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
    fn __concat(
        __return: Ptr<std_basic_string_char__Tr__std_allocator_char__>,
        mut a: Ptr<i8>,
        mut a_n: usize,
        mut b: Ptr<i8>,
        mut b_n: usize,
    ) {
        let string: Ptr<std_basic_string_char__Tr__std_allocator_char__> = __return.clone();
        std_basic_string_char__Tr__std_allocator_char__::constructor_1(__return.clone());
        let _returned_string = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        {
            std_basic_string_char__Tr__std_allocator_char__::reserve_44(
                LvalueRef::bind((string).clone()),
                (a_n).wrapping_add(b_n),
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::append_56(
                LvalueRef::bind((string).clone()),
                (a).clone(),
                a_n,
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::append_56(
                LvalueRef::bind((string).clone()),
                (b).clone(),
                b_n,
            )
        };
        _returned_string.release();
        return;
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
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_i8)
                    .collect::<Box<[i8]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i8>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_string_char__Tr__std_allocator_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_19(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            field!(this, data_).write(field!(other, data_).cloned());
            field!(this, size_).write(field!(other, size_).read());
            field!(this, capacity_).write(field!(other, capacity_).read());
            {
                std_basic_string_char__Tr__std_allocator_char__::__release(LvalueRef::bind(
                    (other).clone(),
                ))
            };
        } else {
            {
                std_basic_string_char__Tr__std_allocator_char__::append_56(
                    LvalueRef::bind(this.clone()),
                    {
                        std_basic_string_char__Tr__std_allocator_char__::data_114(LvalueRef::bind(
                            (other).clone(),
                        ))
                    },
                    field!(other, size_).read(),
                )
            };
            {
                std_basic_string_char__Tr__std_allocator_char__::clear(LvalueRef::bind(
                    (other).clone(),
                ))
            };
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char__Tr__std_allocator_char__::max_size(LvalueRef::bind(this.clone()))
        }) {
            std::process::abort();
        }
        return if (n
            < (2_usize).wrapping_mul({
                std_basic_string_char__Tr__std_allocator_char__::capacity(LvalueRef::bind(
                    this.clone(),
                ))
            }))
            && (n > (anon_79___local as usize))
        {
            (2_usize).wrapping_mul({
                std_basic_string_char__Tr__std_allocator_char__::capacity(LvalueRef::bind(
                    this.clone(),
                ))
            })
        } else {
            n
        };
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_char__Tr__std_allocator_char__::__next_capacity(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        let mut grown: Ptr<i8> = {
            std_basic_string_char__Tr__std_allocator_char__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::__copy(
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
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<i8> = {
            std_basic_string_char__Tr__std_allocator_char__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    pub fn append_61_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        object!(
            chars,
            std_basic_string_char__Tr__std_allocator_char__::constructor_1()
        );
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    std_basic_string_char__Tr__std_allocator_char__::push_back(
                        LvalueRef::bind(chars.as_pointer()),
                        first.read(),
                    )
                };
            }
            first.prefix_inc();
        }
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::append_58(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(chars.as_pointer()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn insert_87_char_ptr_0(
        this: LvalueRef<Self>,
        mut position: Ptr<i8>,
        mut c: i8,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let mut pos: usize = (((position).clone()
            - ({
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    this.clone(),
                ))
            })) as i64) as usize;
        {
            std_basic_string_char__Tr__std_allocator_char__::insert_86(
                LvalueRef::bind(this.clone()),
                pos,
                1_usize,
                c,
            )
        };
        return ({
            std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(this.clone()))
        })
        .offset((pos) as isize);
    }
    pub fn insert_88_char_ptr_0(
        this: LvalueRef<Self>,
        mut position: Ptr<i8>,
        mut n: usize,
        mut c: i8,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let mut pos: usize = (((position).clone()
            - ({
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    this.clone(),
                ))
            })) as i64) as usize;
        {
            std_basic_string_char__Tr__std_allocator_char__::insert_86(
                LvalueRef::bind(this.clone()),
                pos,
                n,
                c,
            )
        };
        return ({
            std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(this.clone()))
        })
        .offset((pos) as isize);
    }
    pub fn insert_89_char_ptr_char_ptr_0_void(
        this: LvalueRef<Self>,
        mut position: Ptr<i8>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let mut pos: usize = (((position).clone()
            - ({
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    this.clone(),
                ))
            })) as i64) as usize;
        {
            temporary!(__tmp_26: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_25: Value<std_basic_string_char__Tr__std_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_25,
                    std_basic_string_char__Tr__std_allocator_char__::constructor_12_1(
                        __tmp_25.as_pointer(),
                        (first).clone(),
                        (last).clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_26 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                        ))
                    )
                );
                std_basic_string_char__Tr__std_allocator_char__::insert_84(
                    LvalueRef::bind(__object),
                    pos,
                    LvalueRef::bind(__tmp_25.as_pointer()),
                )
            }
        };
        return ({
            std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(this.clone()))
        })
        .offset((pos) as isize);
    }
    pub fn insert_90_char_ptr_0(
        this: LvalueRef<Self>,
        mut position: Ptr<i8>,
        list: ParameterObject<CxxInitializerList<i8>>,
    ) -> Ptr<i8> {
        let list = list.as_pointer();
        let this = this.as_pointer();
        let mut pos: usize = (((position).clone()
            - ({
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    this.clone(),
                ))
            })) as i64) as usize;
        {
            std_basic_string_char__Tr__std_allocator_char__::insert_82(
                LvalueRef::bind(this.clone()),
                pos,
                { (*list.upgrade().deref()).begin() },
                { (*list.upgrade().deref()).size() },
            )
        };
        return ({
            std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(this.clone()))
        })
        .offset((pos) as isize);
    }
    pub fn erase_94_char_ptr_0(this: LvalueRef<Self>, mut position: Ptr<i8>) -> Ptr<i8> {
        let this = this.as_pointer();
        let mut pos: usize = (((position).clone()
            - ({
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    this.clone(),
                ))
            })) as i64) as usize;
        {
            std_basic_string_char__Tr__std_allocator_char__::erase(
                LvalueRef::bind(this.clone()),
                pos,
                1_usize,
            )
        };
        return ({
            std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(this.clone()))
        })
        .offset((pos) as isize);
    }
    pub fn replace_103_char_ptr_char_ptr_0_0(
        this: LvalueRef<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
        mut chars: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::replace_97(
                    LvalueRef::bind(this.clone()),
                    (((first).clone()
                        - ({
                            std_basic_string_char__Tr__std_allocator_char__::begin_24(
                                LvalueRef::bind(this.clone()),
                            )
                        })) as i64) as usize,
                    ((last - (first).clone()) as i64) as usize,
                    chars,
                )
            })
            .as_pointer(),
        );
    }
    pub fn replace_104_char_ptr_char_ptr_0_0(
        this: LvalueRef<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
        mut n: usize,
        mut c: i8,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::replace_100(
                    LvalueRef::bind(this.clone()),
                    (((first).clone()
                        - ({
                            std_basic_string_char__Tr__std_allocator_char__::begin_24(
                                LvalueRef::bind(this.clone()),
                            )
                        })) as i64) as usize,
                    ((last - (first).clone()) as i64) as usize,
                    n,
                    c,
                )
            })
            .as_pointer(),
        );
    }
}
impl Destructible for std_basic_string_char__Tr__std_allocator_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char__Tr__std_allocator_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl MoveAssignable for std_basic_string_char__Tr__std_allocator_char__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_string_char__Tr__std_allocator_char__>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::assign_73(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((other).clone()),
                )
            })
            .as_pointer(),
        );
    }
}
thread_local!(
    pub static npos_81: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_add_82(
    __return: Ptr<std_basic_string_char__std_char_traits_char___Al_char__>,
    a: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Al_char__>>,
    mut b: Ptr<i8>,
) {
    let a = a.const_cast();
    {
        std_basic_string_char__std_char_traits_char___Al_char__::__concat(
            __return.clone(),
            {
                std_basic_string_char__std_char_traits_char___Al_char__::data_113(LvalueRef::bind(
                    (a).clone(),
                ))
            },
            field!(a, size_).read(),
            (b).clone(),
            { std_basic_string_char__std_char_traits_char___Al_char__::__length((b).clone()) },
        )
    };
    return;
}
pub fn operator_shl_83(
    os: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    s: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Al_char__>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let os = os.as_pointer();
    let s = s.const_cast();
    return LvalueRef ::bind ( (  { operator_shl_53 ( LvalueRef ::bind ( (os ).clone() ) ,   { std_basic_string_char__std_char_traits_char___Al_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind((s ).clone()) , ) }   , ) }   ).as_pointer() ) ;
}
pub fn operator_shr_84(
    is: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    s: LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__>,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let is = is.as_pointer();
    let s = s.as_pointer();
    {
        let read: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_read = DestroyGuard::new(&read);
        operator_shr_85(
            LvalueRef::bind((is).clone()),
            LvalueRef::bind(read.as_pointer()),
        );
        {
            std_basic_string_char__std_char_traits_char___Al_char__::assign_74(
                LvalueRef::bind((s).clone()),
                read.decay(),
                { (*read.borrow()).len() - 1 },
            )
        };
    }
    return LvalueRef::bind((is).clone());
}
pub fn getline_86(
    is: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    s: LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__>,
    mut delimiter: i8,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let is = is.as_pointer();
    let s = s.as_pointer();
    {
        let read: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_read = DestroyGuard::new(&read);
        {
            getline_87(
                LvalueRef::bind((is).clone()),
                LvalueRef::bind(read.as_pointer()),
                delimiter,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::assign_74(
                LvalueRef::bind((s).clone()),
                read.decay(),
                { (*read.borrow()).len() - 1 },
            )
        };
    }
    return LvalueRef::bind((is).clone());
}
pub type anon_88 = usize;
pub const anon_88___local: anon_88 = 15;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char__std_char_traits_char___Al_char__ {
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
    allocator_: Al_char_,
}
impl std_basic_string_char__std_char_traits_char___Al_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<Al_char_>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(allocator.read());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<std_basic_string_char__std_char_traits_char___Al_char__>,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(field!(other, allocator_).read());
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__release(LvalueRef::bind(
                (other).clone(),
            ))
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i8>,
        allocator: LvalueRef<Const<Al_char_>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char__std_char_traits_char___Al_char__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_char__std_char_traits_char___Al_char__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                {
                    std_basic_string_char__std_char_traits_char___Al_char__::__length(
                        (chars).clone(),
                    )
                },
            )
        };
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
                {
                    std_basic_string_char__std_char_traits_char___Al_char__::data_113(
                        LvalueRef::bind(this.clone()),
                    )
                },
                field!(this, size_).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i8>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_88___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_88___local as usize
        };
    }
    pub fn reserve_44(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        if n > field!(this, capacity_).read() {
            {
                std_basic_string_char__std_char_traits_char___Al_char__::__reallocate(
                    LvalueRef::bind(this.clone()),
                    n,
                )
            };
        }
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__set_size(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__> {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<i8> = {
                std_basic_string_char__std_char_traits_char___Al_char__::__grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
            {
                std_basic_string_char__std_char_traits_char___Al_char__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
            {
                std_basic_string_char__std_char_traits_char___Al_char__::__deallocate(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                    old_capacity,
                )
            };
        } else {
            {
                std_basic_string_char__std_char_traits_char___Al_char__::__copy(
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
                std_basic_string_char__std_char_traits_char___Al_char__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_string_char__std_char_traits_char___Al_char__>,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            if {
                __cpp2rust_takes_memory_24(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_basic_string_char__std_char_traits_char___Al_char__::__deallocate(
                        LvalueRef::bind(this.clone()),
                        field!(this, data_).cloned(),
                        field!(this, capacity_).read(),
                    )
                };
                {
                    std_basic_string_char__std_char_traits_char___Al_char__::__release(
                        LvalueRef::bind(this.clone()),
                    )
                };
                {
                    __cpp2rust_move_allocator_28(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                {
                    std_basic_string_char__std_char_traits_char___Al_char__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_basic_string_char__std_char_traits_char___Al_char__::assign_74(
                        LvalueRef::bind(this.clone()),
                        {
                            std_basic_string_char__std_char_traits_char___Al_char__::data_114(
                                LvalueRef::bind((other).clone()),
                            )
                        },
                        field!(other, size_).read(),
                    )
                };
                {
                    std_basic_string_char__std_char_traits_char___Al_char__::clear(LvalueRef::bind(
                        (other).clone(),
                    ))
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_74(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_char__std_char_traits_char___Al_char__::replace_96(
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
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__> {
        let this = this.as_pointer();
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::erase"),
            )
        };
        n = {
            std_basic_string_char__std_char_traits_char___Al_char__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if n != 0_usize {
            {
                std_basic_string_char__std_char_traits_char___Al_char__::__copy(
                    field!(this, data_).cloned().offset((pos) as isize),
                    field!(this, data_)
                        .cloned()
                        .offset((pos) as isize)
                        .offset((n) as isize),
                    ((field!(this, size_).read()).wrapping_sub(pos)).wrapping_sub(n),
                )
            };
            {
                std_basic_string_char__std_char_traits_char___Al_char__::__set_size(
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
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__> {
        let this = this.as_pointer();
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::replace"),
            )
        };
        n = {
            std_basic_string_char__std_char_traits_char___Al_char__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if chars_n == 0_usize {
            return LvalueRef::bind(
                ({
                    std_basic_string_char__std_char_traits_char___Al_char__::erase(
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
                std_basic_string_char__std_char_traits_char___Al_char__::__next_capacity(
                    LvalueRef::bind(this.clone()),
                    size,
                )
            }
        } else {
            field!(this, capacity_).read()
        };
        let mut replaced: Ptr<i8> = {
            std_basic_string_char__std_char_traits_char___Al_char__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__copy(
                (replaced).clone(),
                {
                    std_basic_string_char__std_char_traits_char___Al_char__::data_114(
                        LvalueRef::bind(this.clone()),
                    )
                },
                pos,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__copy(
                replaced.offset((pos) as isize),
                (chars).clone(),
                chars_n,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__copy(
                replaced.offset((pos) as isize).offset((chars_n) as isize),
                ({
                    std_basic_string_char__std_char_traits_char___Al_char__::data_114(
                        LvalueRef::bind(this.clone()),
                    )
                })
                .offset((pos) as isize)
                .offset((n) as isize),
                ((field!(this, size_).read()).wrapping_sub(pos)).wrapping_sub(n),
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__set_size(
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
            std_basic_string_char__std_char_traits_char___Al_char__::__data(LvalueRef::bind(
                this.clone(),
            ))
        };
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_27: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_27 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_89(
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
    fn __concat(
        __return: Ptr<std_basic_string_char__std_char_traits_char___Al_char__>,
        mut a: Ptr<i8>,
        mut a_n: usize,
        mut b: Ptr<i8>,
        mut b_n: usize,
    ) {
        let string: Ptr<std_basic_string_char__std_char_traits_char___Al_char__> = __return.clone();
        __return.write(<std_basic_string_char__std_char_traits_char___Al_char__>::default());
        let _returned_string = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        {
            std_basic_string_char__std_char_traits_char___Al_char__::reserve_44(
                LvalueRef::bind((string).clone()),
                (a_n).wrapping_add(b_n),
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::append_56(
                LvalueRef::bind((string).clone()),
                (a).clone(),
                a_n,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::append_56(
                LvalueRef::bind((string).clone()),
                (b).clone(),
                b_n,
            )
        };
        _returned_string.release();
        return;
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
                allocator_traits_allocate_90(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    (n).wrapping_add(1_usize),
                )
            };
            {
                let mut i: usize = 0_usize;
                'loop_: while i <= n {
                    'for_body: {
                        {
                            allocator_traits_construct_91(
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
                    allocator_traits_deallocate_92(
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
        other: LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_20(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            field!(this, data_).write(field!(other, data_).cloned());
            field!(this, size_).write(field!(other, size_).read());
            field!(this, capacity_).write(field!(other, capacity_).read());
            {
                std_basic_string_char__std_char_traits_char___Al_char__::__release(LvalueRef::bind(
                    (other).clone(),
                ))
            };
        } else {
            {
                std_basic_string_char__std_char_traits_char___Al_char__::append_56(
                    LvalueRef::bind(this.clone()),
                    {
                        std_basic_string_char__std_char_traits_char___Al_char__::data_114(
                            LvalueRef::bind((other).clone()),
                        )
                    },
                    field!(other, size_).read(),
                )
            };
            {
                std_basic_string_char__std_char_traits_char___Al_char__::clear(LvalueRef::bind(
                    (other).clone(),
                ))
            };
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char__std_char_traits_char___Al_char__::max_size(LvalueRef::bind(
                this.clone(),
            ))
        }) {
            std::process::abort();
        }
        return if (n
            < (2_usize).wrapping_mul({
                std_basic_string_char__std_char_traits_char___Al_char__::capacity(LvalueRef::bind(
                    this.clone(),
                ))
            }))
            && (n > (anon_88___local as usize))
        {
            (2_usize).wrapping_mul({
                std_basic_string_char__std_char_traits_char___Al_char__::capacity(LvalueRef::bind(
                    this.clone(),
                ))
            })
        } else {
            n
        };
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_char__std_char_traits_char___Al_char__::__next_capacity(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        let mut grown: Ptr<i8> = {
            std_basic_string_char__std_char_traits_char___Al_char__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__copy(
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
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<i8> = {
            std_basic_string_char__std_char_traits_char___Al_char__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
}
impl Destructible for std_basic_string_char__std_char_traits_char___Al_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
    }
}
impl MoveAssignable for std_basic_string_char__std_char_traits_char___Al_char__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_string_char__std_char_traits_char___Al_char__>,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_char__std_char_traits_char___Al_char__::assign_73(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((other).clone()),
                )
            })
            .as_pointer(),
        );
    }
}
impl Default for std_basic_string_char__std_char_traits_char___Al_char__ {
    fn default() -> Self {
        {
            std_basic_string_char__std_char_traits_char___Al_char__ {
                data_: Ptr::<i8>::null(),
                size_: 0_usize,
                capacity_: 0_usize,
                empty_: 0_i8,
                allocator_: <Al_char_>::default(),
            }
        }
    }
}
thread_local!(
    pub static npos_93: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub type anon_94 = usize;
pub const anon_94___local: anon_94 = 7;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_short__std_char_traits_short___std_allocator_short__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i16>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: i16,
    #[offset(26)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i16>,
}
impl std_basic_string_short__std_char_traits_short___std_allocator_short__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<i16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i16);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i16>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_94___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_94___local as usize
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i16>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_short__std_char_traits_short___std_allocator_short__> {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<i16> = {
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
            {
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
            {
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__deallocate(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                    old_capacity,
                )
            };
        } else {
            {
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__copy(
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
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_short__std_char_traits_short___std_allocator_short__>,
        >,
    ) -> LvalueRef<std_basic_string_short__std_char_traits_short___std_allocator_short__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (  { std_basic_string_short__std_char_traits_short___std_allocator_short__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_short__std_char_traits_short___std_allocator_short__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i16,
    ) -> LvalueRef<std_basic_string_short__std_char_traits_short___std_allocator_short__> {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__reallocate(
                    LvalueRef::bind(this.clone()),
                    {
                        std_basic_string_short__std_char_traits_short___std_allocator_short__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
                    },
                )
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
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_65(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_short__std_char_traits_short___std_allocator_short__>,
        >,
    ) -> LvalueRef<std_basic_string_short__std_char_traits_short___std_allocator_short__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(
            ({
                std_basic_string_short__std_char_traits_short___std_allocator_short__::append_58(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: i16) {
        let this = this.as_pointer();
        {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::append_60(
                LvalueRef::bind(this.clone()),
                1_usize,
                c,
            )
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i16> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __copy(mut to: Ptr<i16>, mut from: Ptr<i16>, mut n: usize) {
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
            elem!(field!(this, data_).cloned(), n).write(0_i16);
        }
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i16> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_i16)
                    .collect::<Box<[i16]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i16>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_short__std_char_traits_short___std_allocator_short__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            std::process::abort();
        }
        return if (n
            < (2_usize).wrapping_mul({
                std_basic_string_short__std_char_traits_short___std_allocator_short__::capacity(
                    LvalueRef::bind(this.clone()),
                )
            }))
            && (n > (anon_94___local as usize))
        {
            (2_usize).wrapping_mul({
                std_basic_string_short__std_char_traits_short___std_allocator_short__::capacity(
                    LvalueRef::bind(this.clone()),
                )
            })
        } else {
            n
        };
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i16> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__next_capacity(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        let mut grown: Ptr<i16> = {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i16> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<i16> = {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
}
impl Destructible for std_basic_string_short__std_char_traits_short___std_allocator_short__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
thread_local!(
    pub static npos_95: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub type anon_96 = usize;
pub const anon_96___local: anon_96 = 15;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__
{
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
impl std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<u8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u8);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u8>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_96___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_96___local as usize
        };
    }    pub fn append_60 ( this: LvalueRef<Self> , mut n : usize , mut c : u8 , ) -> LvalueRef<std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__ >{
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__::__reallocate ( LvalueRef::bind(this.clone()) ,   { std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , ) }   , )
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
                std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: u8) {
        let this = this.as_pointer();
        {
            std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__::append_60 ( LvalueRef::bind(this.clone()) , 1_usize , c , )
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
                (0..(n).wrapping_add(1_usize))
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
            std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__::max_size ( LvalueRef::bind(this.clone()) , )
        }) {
            std::process::abort();
        }
        return if (   n < ( 2_usize ) . wrapping_mul (   { std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__::capacity ( LvalueRef::bind(this.clone()) , ) }   )   ) && (   n > ( anon_96___local as usize )   ) { ( 2_usize ) . wrapping_mul (   { std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__::capacity ( LvalueRef::bind(this.clone()) , ) }   ) } else { n } ;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<u8> = {
            std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__::__allocate ( LvalueRef::bind(this.clone()) , n , )
        };
        {
            std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__::__copy ( (moved ).clone() , field!(this , data_).cloned() , field!(this , size_).read() , )
        };
        {
            std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
}
impl Destructible for std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , ) }   ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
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
pub fn __cpp2rust_locale_lock_98() -> LvalueRef<bool> {
    return LvalueRef::bind(locked_99.with(|v| v.as_pointer()));
}
thread_local!(
    pub static none_100: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static ctype_101: Value<i32> = Rc::new(RefCell::new(1));
);
thread_local!(
    pub static numeric_102: Value<i32> = Rc::new(RefCell::new(1 << 1));
);
thread_local!(
    pub static collate_103: Value<i32> = Rc::new(RefCell::new(1 << 2));
);
thread_local!(
    pub static time_104: Value<i32> = Rc::new(RefCell::new(1 << 3));
);
thread_local!(
    pub static monetary_105: Value<i32> = Rc::new(RefCell::new(1 << 4));
);
thread_local!(
    pub static messages_106: Value<i32> = Rc::new(RefCell::new(1 << 5));
);
thread_local!(
    pub static all_107: Value<i32> = Rc::new(RefCell::new((1 << 6) - 1));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_locale_facet {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_locale_facet_VTable>,
    #[offset(8)]
    references_: usize,
}
pub struct std_locale_facet_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_locale_facet>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_locale_facet>),
    pub __destroy: fn(Ptr<std_locale_facet>),
}
impl std_locale_facet {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_locale_facet>(c"NSt6locale5facetE"),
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
    };
}
impl std_locale_facet {
    fn delete_virtual(__p: Ptr<std_locale_facet>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_locale_facet {
    fn destroy_virtual(this: LvalueRef<std_locale_facet>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_locale_facet {
    fn constructor_2(this: Ptr<Self>, mut references: usize) {
        field!(this, __vptr).write(VPtr::new(&std_locale_facet::__VTABLE_0));
        field!(this, references_).write(if references != 0_usize { 1 } else { 0 } as usize);
    }
}
impl Destructible for std_locale_facet {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_locale_facet::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct std_locale___category {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_locale_id {
    #[offset(0)]
    index_: usize,
    #[offset(8)]
    category_: i32,
}
impl std_locale_id {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut category: std_locale___category) {
        field!(this, index_).write(0_usize);
        field!(this, category_).write(category.value);
    }
    pub fn __index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_locale_lock_98() }).as_pointer()
            ))
        );
        if field!(this, index_).read() == 0_usize {
            field!(this, index_)
                .write({ *(*last_108.with(Value::clone).borrow_mut()).prefix_inc() });
        }
        return field!(this, index_).read();
    }
    pub fn __get_category(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, category_).read();
    }
}
impl Default for std_locale_id {
    fn default() -> Self {
        {
            std_locale_id {
                index_: 0_usize,
                category_: (0 as i32),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_locale {
    #[offset(0)]
    #[byte_size(8)]
    impl__: Ptr<std___cpp2rust_locale_impl>,
}
impl std_locale {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, impl__).write(Ptr::<std___cpp2rust_locale_impl>::null());
        let global: Ptr<std_locale> = ({ __cpp2rust_global_locale_109() }).as_pointer();
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_locale_lock_98() }).as_pointer()
            ))
        );
        field!(this, impl__).write(field!(global, impl__).cloned());
        {
            let __p = field_ptr!(field!(this, impl__).cloned(), references);
            let __a = 1_usize;
            ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_add(__a));
        };
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std_locale>>) {
        let other = other.const_cast();
        field!(this, impl__).write(field!(other, impl__).cloned());
        {
            let __p = field_ptr!(field!(this, impl__).cloned(), references);
            let __a = 1_usize;
            ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_add(__a));
        };
    }
    pub fn constructor_3(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, impl__).write({ std___cpp2rust_locale_impl::make((name).clone()) });
    }
    pub fn constructor_4(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>) {
        let name = name.const_cast();
        std_locale::constructor_3(this.clone(), name.decay());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_locale>>,
        mut name: Ptr<i8>,
        mut categories: i32,
    ) {
        let other = other.const_cast();
        {
            temporary!(__tmp_28: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_locale::constructor_7(
                this.clone(),
                LvalueRef::bind((other).clone()),
                LvalueRef::bind(temporary!(
                    __tmp_28,
                    std_locale::constructor_3(__tmp_28.as_pointer(), (name).clone())
                )),
                categories,
            )
        };
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_locale>>,
        name: LvalueRef<Const<Vec<i8>>>,
        mut categories: i32,
    ) {
        let other = other.const_cast();
        let name = name.const_cast();
        std_locale::constructor_5(
            this.clone(),
            LvalueRef::bind((other).clone()),
            name.decay(),
            categories,
        );
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_locale>>,
        one: LvalueRef<Const<std_locale>>,
        mut categories: i32,
    ) {
        let other = other.const_cast();
        let one = one.const_cast();
        field!(this, impl__).write({
            let __p = Ptr::alloc(<std___cpp2rust_locale_impl as ZeroInitialization>::zero_init());
            std___cpp2rust_locale_impl::constructor_2(
                __p.clone(),
                LvalueRef::bind(field!(other, impl__).cloned()),
            );
            __p
        });
        {
            std___cpp2rust_locale_impl::replace(
                LvalueRef::bind(field!(this, impl__).cloned()),
                LvalueRef::bind(field!(one, impl__).cloned()),
                categories,
            )
        };
    }
    pub fn operator_ne(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_locale>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return !({
            std_locale::operator_eq(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((other).clone()),
            )
        });
    }
}
impl CopyAssignable for std_locale {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        std_locale::copy_assign(this.clone(), LvalueRef::bind(src.const_cast()));
        this
    }
}
impl MoveAssignable for std_locale {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        std_locale::copy_assign(this.clone(), LvalueRef::bind(src.as_pointer()));
        this
    }
}
pub fn __cpp2rust_is_classic_110(name: LvalueRef<Const<Vec<i8>>>) -> bool {
    let name = name.const_cast();
    return ((Ptr::<i8>::from_string_literal(b"C")).with_c_str(|__s| {
        (*name.upgrade().deref())[..(*name.upgrade().deref()).len().saturating_sub(1)] == *__s
    })) || ((Ptr::<i8>::from_string_literal(b"POSIX")).with_c_str(|__s| {
        (*name.upgrade().deref())[..(*name.upgrade().deref()).len().saturating_sub(1)] == *__s
    }));
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_c_locale {
    #[offset(0)]
    #[byte_size(8)]
    locale_: Ptr<CLocale>,
    #[offset(8)]
    #[byte_size(8)]
    old_: Ptr<CLocale>,
    #[offset(16)]
    is_valid_: bool,
}
impl std___cpp2rust_c_locale {
    pub fn constructor_1(this: Ptr<Self>, mut category: i32, name: LvalueRef<Const<Vec<i8>>>) {
        let name = name.const_cast();
        field!(this, locale_).write(Ptr::<CLocale>::null());
        field!(this, old_).write(libcc2rs::c_uselocale(Ptr::<CLocale>::null()));
        field!(this, is_valid_).write(true);
        if (field!(this, old_).cloned() == (<Ptr<CLocale>>::from_int((-1_i64) as usize)))
            && ({
                basic_string_operator_EqualEqual_111(
                    libcc2rs::c_setlocale(category, Ptr::<i8>::null()),
                    LvalueRef::bind((name).clone()),
                )
            })
        {
            return;
        }
        let __rhs = libcc2rs::c_duplocale(field!(this, old_).cloned());
        field!(this, locale_).write(__rhs);
        let mut changed: Ptr<CLocale> = libcc2rs::c_newlocale(
            if category == 6 {
                (((((((((((1 << 0) | (1 << 1)) | (1 << 2)) | (1 << 3)) | (1 << 4)) | (1 << 5))
                    | (1 << 7))
                    | (1 << 8))
                    | (1 << 9))
                    | (1 << 10))
                    | (1 << 11))
                    | (1 << 12)
            } else {
                1 << category
            },
            name.decay(),
            field!(this, locale_).cloned(),
        );
        field!(this, is_valid_).write(!((changed).is_null()));
        if field!(this, is_valid_).read() {
            field!(this, locale_).write((changed).clone());
        }
        libcc2rs::c_uselocale(field!(this, locale_).cloned());
    }
    pub fn is_valid(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, is_valid_).read();
    }
}
impl Destructible for std___cpp2rust_c_locale {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(this, locale_).cloned()).is_null()) {
            libcc2rs::c_uselocale(field!(this, old_).cloned());
            libcc2rs::c_freelocale(field!(this, locale_).cloned());
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct std___cpp2rust_locale_facet {
    #[offset(0)]
    #[byte_size(8)]
    pub facet: Ptr<std_locale_facet>,
    #[offset(8)]
    pub category: i32,
    #[offset(12)]
    pub is_made: bool,
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(64)]
pub struct std___cpp2rust_locale_impl {
    #[offset(0)]
    pub references: usize,
    #[offset(8)]
    pub is_named: bool,
    #[offset(16)]
    #[byte_size(24)]
    pub facets: CxxVector<std___cpp2rust_locale_facet>,
    #[offset(40)]
    #[byte_size(24)]
    pub names: CxxVector<Vec<i8>>,
}
impl std___cpp2rust_locale_impl {
    pub fn constructor_1(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>) {
        let name = name.const_cast();
        field!(this, references).write(1_usize);
        field!(this, is_named).write(true);
        CxxVector::construct(field_ptr!(this, facets), (64_usize,));
        CxxVector::construct(
            field_ptr!(this, names),
            (7_usize, ((name).clone()).bind_lvalue_const()),
        );
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_locale_impl>>) {
        let other = other.const_cast();
        field!(this, references).write(1_usize);
        field!(this, is_named).write(field!(other, is_named).read());
        CxxVector::construct(field_ptr!(this, facets), ());
        CxxVector::construct(
            field_ptr!(this, names),
            ((field_ptr!(other, names)).bind_lvalue_const(),),
        );
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_locale_lock_98() }).as_pointer()
            ))
        );
        CopyAssignable::copy_assign(
            (field_ptr!(this, facets)).bind_lvalue(),
            (field_ptr!(other, facets)).bind_lvalue_const(),
        )
        .as_pointer();
        {
            let __begin2: Value<RandomAccessIterator<std___cpp2rust_locale_facet>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).facets).begin()));
            let __end2: Value<RandomAccessIterator<std___cpp2rust_locale_facet>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).facets).end()));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let it: Ptr<std___cpp2rust_locale_facet> =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .as_pointer();
                {
                    std___cpp2rust_locale_impl::acquire(field!(it, facet).cloned())
                };
            }
        }
    }
    pub fn acquire(mut facet: Ptr<std_locale_facet>) {
        if !((facet).is_null()) {
            {
                let __p = field_ptr!(facet, references_);
                let __a = 1_usize;
                ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_add(__a));
            };
        }
    }
    pub fn release(mut facet: Ptr<std_locale_facet>) {
        if (!((facet).is_null()))
            && ({
                let __p = field_ptr!(facet, references_);
                let __a = 1_usize;
                ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_sub(__a)).1
            } == 0_usize)
        {
            {
                let __p = (facet).clone();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
        }
    }
    pub fn set(
        this: LvalueRef<Self>,
        mut index: usize,
        mut facet: Ptr<std_locale_facet>,
        mut category: i32,
        mut is_made: bool,
    ) {
        let this = this.as_pointer();
        if index >= ((*this.upgrade().deref()).facets).size() {
            CxxVector::resize(
                (field_ptr!(this, facets)).bind_lvalue(),
                (index).wrapping_add(1_usize),
            );
        }
        ({ std___cpp2rust_locale_impl::acquire((facet).clone()) });
        let mut old: Ptr<std_locale_facet> =
            field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).cloned();
        field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).write((facet).clone());
        field!(
            { ((*this.upgrade().deref()).facets).element(index) },
            category
        )
        .write(category);
        field!(
            { ((*this.upgrade().deref()).facets).element(index) },
            is_made
        )
        .write(is_made);
        {
            std___cpp2rust_locale_impl::release((old).clone())
        };
    }
    pub fn add(
        this: LvalueRef<Self>,
        mut index: usize,
        mut facet: Ptr<std_locale_facet>,
        mut category: i32,
    ) -> Ptr<std_locale_facet> {
        let this = this.as_pointer();
        {
            std___cpp2rust_locale_impl::acquire((facet).clone())
        };
        {
            object!(
                lock,
                std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                    ({ __cpp2rust_locale_lock_98() }).as_pointer()
                ))
            );
            if index >= ((*this.upgrade().deref()).facets).size() {
                CxxVector::resize(
                    (field_ptr!(this, facets)).bind_lvalue(),
                    (index).wrapping_add(1_usize),
                );
            }
            if (field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).cloned())
                .is_null()
            {
                field!({ ((*this.upgrade().deref()).facets).element(index) }, facet)
                    .write((facet).clone());
                field!(
                    { ((*this.upgrade().deref()).facets).element(index) },
                    category
                )
                .write(category);
                field!(
                    { ((*this.upgrade().deref()).facets).element(index) },
                    is_made
                )
                .write(true);
                return facet;
            }
        }
        ({ std___cpp2rust_locale_impl::release((facet).clone()) });
        return { std___cpp2rust_locale_impl::find(LvalueRef::bind(this.clone()), index) };
    }
    pub fn find(this: LvalueRef<Const<Self>>, mut index: usize) -> Ptr<std_locale_facet> {
        let this = this.const_cast();
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_locale_lock_98() }).as_pointer()
            ))
        );
        return if index < ((*this.upgrade().deref()).facets).size() {
            field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).cloned()
        } else {
            Ptr::<std_locale_facet>::null()
        };
    }
    pub fn replace(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std___cpp2rust_locale_impl>>,
        mut categories: i32,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        object!(
            copy,
            std___cpp2rust_locale_impl::constructor_2(LvalueRef::bind((other).clone()))
        );
        {
            let mut i: usize = 1_usize;
            'loop_: while i < ((*this.upgrade().deref()).facets).size() {
                'for_body: {
                    if (field!({ ((*this.upgrade().deref()).facets).element(i) }, category).read()
                        & categories)
                        != 0
                    {
                        {
                            std___cpp2rust_locale_impl::set(
                                LvalueRef::bind(this.clone()),
                                i,
                                Ptr::<std_locale_facet>::null(),
                                0 as i32,
                                false,
                            )
                        };
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 1_usize;
            'loop_: while i < ((*copy.borrow()).facets).size() {
                'for_body: {
                    if (field!({ ((*copy.borrow()).facets).element(i) }, category).read()
                        & categories)
                        != 0
                    {
                        {
                            std___cpp2rust_locale_impl::set(
                                LvalueRef::bind(this.clone()),
                                i,
                                field!({ ((*copy.borrow()).facets).element(i) }, facet).cloned(),
                                field!({ ((*copy.borrow()).facets).element(i) }, category).read(),
                                field!({ ((*copy.borrow()).facets).element(i) }, is_made).read(),
                            )
                        };
                    }
                }
                i.prefix_inc();
            }
        }
        field!(this, is_named)
            .write((field!(this, is_named).read()) && (field!(other, is_named).read()));
        {
            let mut i: i32 = 0;
            'loop_: while i < 6 {
                'for_body: {
                    if (categories & (1 << i)) != 0 {
                        match ({ ((*this.upgrade().deref()).names).element(i as usize) }, {
                            ((*other.upgrade().deref()).names).element(i as usize)
                        }) {
                            (__tmp_29, __tmp_30) => {
                                __tmp_29.write({ (*__tmp_30.upgrade().deref()).clone() });
                            }
                        };
                    }
                }
                i.prefix_inc();
            }
        }
    }
    pub fn name(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        let mut same: bool = true;
        {
            let __begin2: Value<RandomAccessIterator<Vec<i8>>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).names).begin()));
            let __end2: Value<RandomAccessIterator<Vec<i8>>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).names).end()));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let it: Ptr<Vec<i8>> =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .const_cast();
                same = (same)
                    && ((&(*it.upgrade().deref()))
                        == (&(*({ ((*this.upgrade().deref()).names).element(0_usize) })
                            .upgrade()
                            .deref())));
            }
        }
        if (!(field!(this, is_named).read())) || (same) {
            __return.write(if field!(this, is_named).read() {
                (*({ ((*this.upgrade().deref()).names).element(0_usize) })
                    .upgrade()
                    .deref())
                .clone()
            } else {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"*")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }
            });
            return;
        }
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let mut i: i32 = 0;
            'loop_: while i < 12 {
                'for_body: {
                    if i != 0 {
                        {
                            (*result.borrow_mut()).append_chars(&[';' as i8]);
                        };
                    }
                    {
                        let mut __tmp_31 = {
                            {
                                let __idx0 = (i) as usize;
                                kinds_112.with(|rc| rc.borrow()[__idx0].clone())
                            }
                        };
                        let __s = (__tmp_31).to_c_bytes();
                        (*result.borrow_mut()).append_chars(&__s);
                    };
                    {
                        (*result.borrow_mut()).append_chars(&['=' as i8]);
                    };
                    {
                        let mut __tmp_32 = {
                            (*({
                                ((*this.upgrade().deref()).names).element(if i < 6 {
                                    {
                                        let __idx0 = (i) as usize;
                                        order_113.with(|rc| rc.borrow()[__idx0])
                                    }
                                } else {
                                    6
                                }
                                    as usize)
                            })
                            .upgrade()
                            .deref())
                            .clone()
                        };
                        (*result.borrow_mut()).append_chars((__tmp_32).chars());
                    };
                }
                i.prefix_inc();
            }
        }
        __return.write((*result.borrow_mut()).take_chars());
        return;
    }
    pub fn make(mut name: Ptr<i8>) -> Ptr<std___cpp2rust_locale_impl> {
        if (name).is_null() {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                    std_runtime_error::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"locale::locale null not valid"),
                    );
                    __p
                },
                "runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
        let text: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (name).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        let _dtor_text = DestroyGuard::new(&text);
        let mut impl_: Ptr<std___cpp2rust_locale_impl> = {
            let __p = Ptr::alloc(<std___cpp2rust_locale_impl as ZeroInitialization>::zero_init());
            std___cpp2rust_locale_impl::constructor_1(
                __p.clone(),
                LvalueRef::bind(text.as_pointer()),
            );
            __p
        };
        if (*text.borrow()).len() <= 1 {
            object!(other, Vec<i8>, |other| {
                temporary!(__tmp_33: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_33 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std___cpp2rust_locale_impl::environment(
                        other.clone(),
                        Ptr::<i8>::from_string_literal(b"LANG"),
                        LvalueRef::bind(__tmp_33.as_pointer()),
                    )
                }
            });
            object!(any, Vec<i8>, |any| {
                temporary!(__tmp_34: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_34 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std___cpp2rust_locale_impl::environment(
                        any.clone(),
                        Ptr::<i8>::from_string_literal(b"LC_ALL"),
                        LvalueRef::bind(__tmp_34.as_pointer()),
                    )
                }
            });
            {
                let mut i: i32 = 0;
                'loop_: while i < 7 {
                    'for_body: {
                        {
                            temporary!(__tmp_37: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            match (
                                { ((*impl_.upgrade().deref()).names).element(i as usize) },
                                temporary!(
                                    __tmp_37,
                                    if !((*any.borrow()).len() <= 1) {
                                        (__tmp_37.as_pointer()).write((*any.borrow()).clone());
                                    } else {
                                        if i < 6 {
                                            {
                                                std___cpp2rust_locale_impl::environment(
                                                    __tmp_37.as_pointer(),
                                                    {
                                                        let __idx0 = (i) as usize;
                                                        kinds_114
                                                            .with(|rc| rc.borrow()[__idx0].clone())
                                                    },
                                                    LvalueRef::bind(other.as_pointer()),
                                                )
                                            };
                                        } else {
                                            (__tmp_37.as_pointer())
                                                .write((*other.borrow()).clone());
                                        };
                                    }
                                ),
                            ) {
                                (__tmp_35, __tmp_36) => {
                                    __tmp_35.write(
                                        __tmp_36.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                                    );
                                }
                            }
                        };
                    }
                    i.prefix_inc();
                }
            }
        } else if (*text.borrow()).find_chars(&['=' as i8], 0_usize) != usize::MAX {
            {
                let mut i: i32 = 0;
                'loop_: while i < 6 {
                    'for_body: {
                        let mut begin: usize = {
                            temporary!(__tmp_38: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            (*text.borrow()).find_chars(
                                (*temporary!(
                                    __tmp_38 = Rc::new(RefCell::new({
                                        let mut __tmp2 = {
                                            let mut __bytes = ({
                                                let __idx0 = (i) as usize;
                                                kinds_114.with(|rc| rc.borrow()[__idx0].clone())
                                            })
                                            .to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        };
                                        __tmp2.pop();
                                        (Ptr::<i8>::from_string_literal(b"="))
                                            .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                        __tmp2.push(0);
                                        __tmp2
                                    }))
                                )
                                .upgrade()
                                .deref())
                                .chars(),
                                0_usize,
                            )
                        };
                        if begin != usize::MAX {
                            begin = ((*text.borrow()).find_chars(&['=' as i8], begin))
                                .wrapping_add(1_usize);
                            let mut end: usize = (*text.borrow()).find_chars(&[';' as i8], begin);
                            {
                                temporary!(__tmp_41: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                match (
                                    { ((*impl_.upgrade().deref()).names).element(i as usize) },
                                    temporary!(
                                        __tmp_41 = Rc::new(RefCell::new({
                                            let mut __tmp1 = (*text.borrow())[(begin)
                                                ..::std::cmp::min(
                                                    (begin).saturating_add(if end == usize::MAX {
                                                        usize::MAX
                                                    } else {
                                                        (end).wrapping_sub(begin)
                                                    }),
                                                    (*text.borrow()).len().saturating_sub(1),
                                                )]
                                                .to_vec();
                                            __tmp1.push(0);
                                            __tmp1
                                        }))
                                    ),
                                ) {
                                    (__tmp_39, __tmp_40) => {
                                        __tmp_39.write(
                                            __tmp_40.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                                        );
                                    }
                                }
                            };
                        }
                    }
                    i.prefix_inc();
                }
            }
            match ({ ((*impl_.upgrade().deref()).names).element(6_usize) }, {
                ((*impl_.upgrade().deref()).names).element(0_usize)
            }) {
                (__tmp_42, __tmp_43) => {
                    __tmp_42.write({ (*__tmp_43.upgrade().deref()).clone() });
                }
            };
        }
        {
            let __begin2: Value<RandomAccessIterator<Vec<i8>>> =
                Rc::new(RefCell::new(((*impl_.upgrade().deref()).names).begin()));
            let __end2: Value<RandomAccessIterator<Vec<i8>>> =
                Rc::new(RefCell::new(((*impl_.upgrade().deref()).names).end()));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let it: Ptr<Vec<i8>> =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .as_pointer();
                if { __cpp2rust_is_classic_110(LvalueRef::bind((it).clone())) } {
                    {
                        let __s = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                        it.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
                    };
                } else if {
                    temporary!(__tmp_44: Value<std___cpp2rust_c_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    !({
                        std___cpp2rust_c_locale::is_valid(LvalueRef::bind(temporary!(
                            __tmp_44,
                            std___cpp2rust_c_locale::constructor_1(
                                __tmp_44.as_pointer(),
                                6,
                                LvalueRef::bind((it).clone())
                            )
                        )))
                    })
                } {
                    {
                        let __p = (impl_).clone();
                        if !__p.is_null() {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                            __p.delete();
                        }
                    };
                    ::libcc2rs::throw(
                        {
                            let __p =
                                Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                            std_runtime_error::constructor_2(
                                __p.clone(),
                                Ptr::<i8>::from_string_literal(
                                    b"locale::facet::_S_create_c_locale name not valid",
                                ),
                            );
                            __p
                        },
                        "runtime_error",
                        [
                            ("St13runtime_error", |__p| Box::new(__p)),
                            ("St9exception", |__p| {
                                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                            }),
                        ],
                    );
                }
            }
        }
        return impl_;
    }
    fn environment(
        __return: Ptr<Vec<i8>>,
        mut variable: Ptr<i8>,
        other: LvalueRef<Const<Vec<i8>>>,
    ) {
        let other = other.const_cast();
        let mut value: Ptr<i8> = {
            use ::std::os::unix::ffi::OsStrExt;
            match (variable)
                .with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name)))
            {
                Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
                None => Ptr::null(),
            }
        };
        __return.write(
            if (!((value).is_null())) && (((value.read()) as i32) != (('\0' as i8) as i32)) {
                {
                    let mut __bytes = (value).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }
            } else {
                (*other.upgrade().deref()).clone()
            },
        );
        return;
    }
}
impl Destructible for std___cpp2rust_locale_impl {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut i: usize = 0_usize;
            'loop_: while i < ((*this.upgrade().deref()).facets).size() {
                'for_body: {
                    {
                        std___cpp2rust_locale_impl::set(
                            LvalueRef::bind(this.clone()),
                            i,
                            Ptr::<std_locale_facet>::null(),
                            0 as i32,
                            false,
                        )
                    };
                }
                i.prefix_inc();
            }
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, names)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, facets)));
    }
}
impl std_locale {
    pub fn classic() -> LvalueRef<Const<std_locale>> {
        let _ = classic_115.with(|_| ());
        return LvalueRef::bind(classic_115.with(|v| v.as_pointer()));
    }
}
pub fn __cpp2rust_global_locale_109() -> LvalueRef<std_locale> {
    let _ = global_116.with(|_| ());
    return LvalueRef::bind(global_116.with(|v| v.as_pointer()));
}
impl Destructible for std_locale {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if {
            let __p = field_ptr!(field!(this, impl__).cloned(), references);
            let __a = 1_usize;
            ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_sub(__a)).1
        } == 0_usize
        {
            {
                let __p = field!(this, impl__).cloned();
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
        }
    }
}
impl std_locale {
    pub fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_locale>>,
    ) -> LvalueRef<Const<std_locale>> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __p = field_ptr!(field!(other, impl__).cloned(), references);
            let __a = 1_usize;
            ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_add(__a));
        };
        if {
            let __p = field_ptr!(field!(this, impl__).cloned(), references);
            let __a = 1_usize;
            ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_sub(__a)).1
        } == 0_usize
        {
            {
                let __p = field!(this, impl__).cloned();
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
        }
        field!(this, impl__).write(field!(other, impl__).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl std_locale {
    pub fn name(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std___cpp2rust_locale_impl::name(
                LvalueRef::bind(field!(this, impl__).cloned()),
                __return.clone(),
            )
        };
        return;
    }
}
impl std_locale {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_locale>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ field!(this, impl__).cloned() } == { field!(other, impl__).cloned() })
            || ((field!(field!(this, impl__).cloned(), is_named).read())
                && (field!(field!(other, impl__).cloned(), is_named).read())
                && (Cpp17EqualityComparable::is_equal(
                    (field_ptr!(field!(this, impl__).cloned(), names)).bind_lvalue_const(),
                    (field_ptr!(field!(other, impl__).cloned(), names)).bind_lvalue_const(),
                )));
    }
}
impl std_locale {
    pub fn global(__return: Ptr<std_locale>, loc: LvalueRef<Const<std_locale>>) {
        let loc = loc.const_cast();
        let global: Ptr<std_locale> = ({ __cpp2rust_global_locale_109() }).as_pointer();
        let old: Ptr<std_locale> = __return.clone();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind((loc).clone()));
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        {
            object!(
                lock,
                std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                    ({ __cpp2rust_locale_lock_98() }).as_pointer()
                ))
            );
            swap(
                (field_ptr!(global, impl__)).bind_lvalue(),
                (field_ptr!(old, impl__)).bind_lvalue(),
            );
        }
        if {
            temporary!(__tmp_46: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_46, {
                std_locale::name(LvalueRef::bind((loc).clone()), __tmp_46.as_pointer())
            }),)
            {
                (__tmp_45,) => (Ptr::<i8>::from_string_literal(b"*")).with_c_str(|__s| {
                    (*__tmp_45.upgrade().deref())
                        [..(*__tmp_45.upgrade().deref()).len().saturating_sub(1)]
                        != *__s
                }),
            }
        } {
            {
                temporary!(__tmp_47: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                libcc2rs::c_setlocale(
                    6,
                    temporary!(__tmp_47, {
                        std_locale::name(LvalueRef::bind((loc).clone()), __tmp_47.as_pointer())
                    })
                    .decay(),
                )
            };
        }
        _returned_old.release();
        return;
    }
}
impl std_locale {
    pub fn __find(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
    ) -> Ptr<std_locale_facet> {
        let this = this.const_cast();
        let which = which.const_cast();
        return {
            std___cpp2rust_locale_impl::find(LvalueRef::bind(field!(this, impl__).cloned()), {
                std_locale_id::__index(LvalueRef::bind((which).clone()))
            })
        };
    }
}
impl std_locale {
    pub fn __install(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
        mut added: Ptr<std_locale_facet>,
    ) {
        let this = this.const_cast();
        let which = which.const_cast();
        {
            std___cpp2rust_locale_impl::set(
                LvalueRef::bind(field!(this, impl__).cloned()),
                { std_locale_id::__index(LvalueRef::bind((which).clone())) },
                (added).clone(),
                { std_locale_id::__get_category(LvalueRef::bind((which).clone())) },
                false,
            )
        };
    }
}
impl std_locale {
    pub fn __add(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
        mut made: Ptr<std_locale_facet>,
    ) -> Ptr<std_locale_facet> {
        let this = this.const_cast();
        let which = which.const_cast();
        return {
            std___cpp2rust_locale_impl::add(
                LvalueRef::bind(field!(this, impl__).cloned()),
                { std_locale_id::__index(LvalueRef::bind((which).clone())) },
                made,
                { std_locale_id::__get_category(LvalueRef::bind((which).clone())) },
            )
        };
    }
}
impl std_locale {
    pub fn __name_of(this: LvalueRef<Const<Self>>, mut category: i32) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        let mut index: i32 = 0;
        'loop_: while (category >> index) != 1 {
            index.prefix_inc();
        }
        return LvalueRef::bind({
            ((*field!(this, impl__).cloned().upgrade().deref()).names).element(index as usize)
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_standard_facet_std_ctype_char__ {}
impl std___cpp2rust_standard_facet_std_ctype_char__ {
    pub fn make(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_ctype_char_> {
        let loc = loc.const_cast();
        let name: Ptr<Vec<i8>> =
            ({ std_locale::__name_of(LvalueRef::bind((loc).clone()), 1 as i32) }).const_cast();
        if { __cpp2rust_is_classic_110(LvalueRef::bind((name).clone())) } {
            return {
                let __p = Ptr::alloc(<std_ctype_char_ as ZeroInitialization>::zero_init());
                std_ctype_char_::constructor_1(__p.clone(), Ptr::<u16>::null(), false, 0_usize);
                __p
            };
        }
        return ({
            let __p = Ptr::alloc(<std_ctype_byname_char_ as ZeroInitialization>::zero_init());
            std_ctype_byname_char_::constructor_2(
                __p.clone(),
                LvalueRef::bind((name).clone()),
                0_usize,
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_standard_facet_std_ctype_wchar_t__ {}
impl std___cpp2rust_standard_facet_std_ctype_wchar_t__ {
    pub fn make(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_ctype_wchar_t_> {
        let loc = loc.const_cast();
        let name: Ptr<Vec<i8>> =
            ({ std_locale::__name_of(LvalueRef::bind((loc).clone()), 1 as i32) }).const_cast();
        if { __cpp2rust_is_classic_110(LvalueRef::bind((name).clone())) } {
            return {
                let __p = Ptr::alloc(<std_ctype_wchar_t_ as ZeroInitialization>::zero_init());
                std_ctype_wchar_t_::constructor_1(__p.clone(), 0_usize);
                __p
            };
        }
        return ({
            let __p = Ptr::alloc(<std_ctype_byname_wchar_t_ as ZeroInitialization>::zero_init());
            std_ctype_byname_wchar_t_::constructor_2(
                __p.clone(),
                LvalueRef::bind((name).clone()),
                0_usize,
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
}
pub fn __cpp2rust_find_facet_117(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_ctype_char_> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = {
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_118.with(|v| v.as_pointer())),
        )
    };
    if (found).is_null() {
        found = ({
            std___cpp2rust_standard_facet_std_ctype_char__::make(LvalueRef::bind((loc).clone()))
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
        if (found).is_null() {
            return Ptr::<std_ctype_char_>::null();
        }
        found = {
            std_locale::__add(
                LvalueRef::bind((loc).clone()),
                LvalueRef::bind(id_118.with(|v| v.as_pointer())),
                (found).clone(),
            )
        };
    }
    return {
        let __p = found;
        if __p.is_null() {
            Ptr::<std_ctype_char_>::null()
        } else {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__cast;
            __f(__p.clone(), ::std::any::TypeId::of::<std_ctype_char_>())
                .map_or(Ptr::<std_ctype_char_>::null(), |__r| {
                    *__r.downcast().unwrap()
                })
        }
    };
}
pub fn __cpp2rust_find_facet_119(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_ctype_wchar_t_> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = {
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_120.with(|v| v.as_pointer())),
        )
    };
    if (found).is_null() {
        found = ({
            std___cpp2rust_standard_facet_std_ctype_wchar_t__::make(LvalueRef::bind((loc).clone()))
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
        if (found).is_null() {
            return Ptr::<std_ctype_wchar_t_>::null();
        }
        found = {
            std_locale::__add(
                LvalueRef::bind((loc).clone()),
                LvalueRef::bind(id_120.with(|v| v.as_pointer())),
                (found).clone(),
            )
        };
    }
    return {
        let __p = found;
        if __p.is_null() {
            Ptr::<std_ctype_wchar_t_>::null()
        } else {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__cast;
            __f(__p.clone(), ::std::any::TypeId::of::<std_ctype_wchar_t_>())
                .map_or(Ptr::<std_ctype_wchar_t_>::null(), |__r| {
                    *__r.downcast().unwrap()
                })
        }
    };
}
pub fn use_facet_70(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_ctype_char_>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_ctype_char_> =
        { __cpp2rust_find_facet_117(LvalueRef::bind((loc).clone())) };
    if (found).is_null() {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_cast as ZeroInitialization>::zero_init());
                std_bad_cast::constructor_1(__p.clone());
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
            ],
        );
    }
    return LvalueRef::bind(found);
}
pub fn use_facet_121(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_ctype_wchar_t_>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_ctype_wchar_t_> =
        { __cpp2rust_find_facet_119(LvalueRef::bind((loc).clone())) };
    if (found).is_null() {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_cast as ZeroInitialization>::zero_init());
                std_bad_cast::constructor_1(__p.clone());
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
            ],
        );
    }
    return LvalueRef::bind(found);
}
thread_local!(
    static locked_99: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    static last_108: Value<usize> = Rc::new(RefCell::new(0_usize));
);
thread_local!(
    static kinds_112: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"LC_CTYPE"),
        Ptr::<i8>::from_string_literal(b"LC_NUMERIC"),
        Ptr::<i8>::from_string_literal(b"LC_TIME"),
        Ptr::<i8>::from_string_literal(b"LC_COLLATE"),
        Ptr::<i8>::from_string_literal(b"LC_MONETARY"),
        Ptr::<i8>::from_string_literal(b"LC_MESSAGES"),
        Ptr::<i8>::from_string_literal(b"LC_PAPER"),
        Ptr::<i8>::from_string_literal(b"LC_NAME"),
        Ptr::<i8>::from_string_literal(b"LC_ADDRESS"),
        Ptr::<i8>::from_string_literal(b"LC_TELEPHONE"),
        Ptr::<i8>::from_string_literal(b"LC_MEASUREMENT"),
        Ptr::<i8>::from_string_literal(b"LC_IDENTIFICATION"),
    ])));
);
thread_local!(
    static order_113: Value<Box<[i32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 3, 2, 4, 5])));
);
thread_local!(
    static kinds_114: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"LC_CTYPE"),
        Ptr::<i8>::from_string_literal(b"LC_NUMERIC"),
        Ptr::<i8>::from_string_literal(b"LC_COLLATE"),
        Ptr::<i8>::from_string_literal(b"LC_TIME"),
        Ptr::<i8>::from_string_literal(b"LC_MONETARY"),
        Ptr::<i8>::from_string_literal(b"LC_MESSAGES"),
    ])));
);
thread_local!(
    static classic_115: Value<std_locale> = {
        let __static: Value<std_locale> = {
            let __v: Value<std_locale> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_locale::constructor_3(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"C"));
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                classic_115.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static global_116: Value<std_locale> = {
        let __static: Value<std_locale> = {
            let __v: Value<std_locale> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_locale::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(({ std_locale::classic() }).const_cast()),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                global_116.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits, CppRecord, Destructible)]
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
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return this != (other);
    }
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return this < (other);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
                LvalueRef::bind(({ generic_category_122() }).const_cast()),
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
                category_: (({ generic_category_122() }).const_cast()),
            }
        }
    }
}
impl std_error_code {
    pub fn constructor_3_1(this: Ptr<Self>, mut e: std_io_errc) {
        this.write({ make_error_code_123(e) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
                LvalueRef::bind(({ system_category_124() }).const_cast()),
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
                category_: (({ system_category_124() }).const_cast()),
            }
        }
    }
}
pub fn operator_eq_125(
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
            temporary!(__tmp_48: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_48 = Rc::new(RefCell::new({
                        std_error_category::default_error_condition_virtual(
                            LvalueRef::bind(this.clone()),
                            code,
                        )
                    }))
                );
                operator_eq_125(
                    LvalueRef::bind(__tmp_48.as_pointer()),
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
#[derive(TypeTraits, CppRecord, Destructible)]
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
#[derive(TypeTraits, CppRecord, Destructible)]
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
                    LvalueRef::bind(({ generic_category_122() }).const_cast()),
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
pub fn generic_category_122() -> LvalueRef<Const<std_error_category>> {
    let _ = category_126.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_126.with(|v| v.as_pointer()), __base));
}
pub fn system_category_124() -> LvalueRef<Const<std_error_category>> {
    let _ = category_127.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_127.with(|v| v.as_pointer()), __base));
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
            temporary!(__tmp_49: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(__tmp_49, {
                    std_error_code::message(
                        LvalueRef::bind(code.as_pointer()),
                        __tmp_49.as_pointer(),
                    )
                })),
            )
        };
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, code: std_error_code, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_51: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_50: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_50 = Rc::new(RefCell::new({
                        let mut __s = {
                            let mut r = { (*what.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        };
                        __s.append_chars(
                            (*temporary!(__tmp_51, {
                                std_error_code::message(
                                    LvalueRef::bind(code.as_pointer()),
                                    __tmp_51.as_pointer(),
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
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, mut code: std_error_code, mut what: Ptr<i8>) {
        {
            temporary!(__tmp_52: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_52 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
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
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: Ptr<i8>,
    ) {
        let category = category.const_cast();
        {
            temporary!(__tmp_53: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                    __tmp_53 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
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
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_.clone() });
    }
}
thread_local!(
    static category_126: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_126.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static category_127: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_127.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub type std__Ios_Fmtflags = i32;
pub const std__Ios_Fmtflags__S_boolalpha: std__Ios_Fmtflags = 1;
pub const std__Ios_Fmtflags__S_dec: std__Ios_Fmtflags = 2;
pub const std__Ios_Fmtflags__S_fixed: std__Ios_Fmtflags = 4;
pub const std__Ios_Fmtflags__S_hex: std__Ios_Fmtflags = 8;
pub const std__Ios_Fmtflags__S_internal: std__Ios_Fmtflags = 16;
pub const std__Ios_Fmtflags__S_left: std__Ios_Fmtflags = 32;
pub const std__Ios_Fmtflags__S_oct: std__Ios_Fmtflags = 64;
pub const std__Ios_Fmtflags__S_right: std__Ios_Fmtflags = 128;
pub const std__Ios_Fmtflags__S_scientific: std__Ios_Fmtflags = 256;
pub const std__Ios_Fmtflags__S_showbase: std__Ios_Fmtflags = 512;
pub const std__Ios_Fmtflags__S_showpoint: std__Ios_Fmtflags = 1024;
pub const std__Ios_Fmtflags__S_showpos: std__Ios_Fmtflags = 2048;
pub const std__Ios_Fmtflags__S_skipws: std__Ios_Fmtflags = 4096;
pub const std__Ios_Fmtflags__S_unitbuf: std__Ios_Fmtflags = 8192;
pub const std__Ios_Fmtflags__S_uppercase: std__Ios_Fmtflags = 16384;
pub fn operator_bitand_128(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) & (b as i32)) as std__Ios_Fmtflags;
}
pub fn operator_bitor_129(mut a: std__Ios_Fmtflags, mut b: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return ((a as i32) | (b as i32)) as std__Ios_Fmtflags;
}
pub fn operator_bitnot_130(mut a: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return (!(a as i32)) as std__Ios_Fmtflags;
}
pub fn operator_bitor_assign_131(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitor_129(a.read(), b) } }, (a).clone()) {
            (__tmp_55, __tmp_54) => {
                __tmp_54.write(__tmp_55);
                __tmp_54
            }
        },
    );
}
pub fn operator_bitand_assign_132(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitand_128(a.read(), b) } }, (a).clone()) {
            (__tmp_57, __tmp_56) => {
                __tmp_56.write(__tmp_57);
                __tmp_56
            }
        },
    );
}
pub type std__Ios_Openmode = i32;
pub const std__Ios_Openmode__S_app: std__Ios_Openmode = 1;
pub const std__Ios_Openmode__S_ate: std__Ios_Openmode = 2;
pub const std__Ios_Openmode__S_bin: std__Ios_Openmode = 4;
pub const std__Ios_Openmode__S_in: std__Ios_Openmode = 8;
pub const std__Ios_Openmode__S_out: std__Ios_Openmode = 16;
pub const std__Ios_Openmode__S_trunc: std__Ios_Openmode = 32;
pub const std__Ios_Openmode__S_noreplace: std__Ios_Openmode = 64;
pub fn operator_bitand_133(
    mut a: std__Ios_Openmode,
    mut b: std__Ios_Openmode,
) -> std__Ios_Openmode {
    return ((a as i32) & (b as i32)) as std__Ios_Openmode;
}
pub fn operator_bitor_134(mut a: std__Ios_Openmode, mut b: std__Ios_Openmode) -> std__Ios_Openmode {
    return ((a as i32) | (b as i32)) as std__Ios_Openmode;
}
pub type std__Ios_Iostate = i32;
pub const std__Ios_Iostate__S_goodbit: std__Ios_Iostate = 0;
pub const std__Ios_Iostate__S_badbit: std__Ios_Iostate = 1;
pub const std__Ios_Iostate__S_eofbit: std__Ios_Iostate = 2;
pub const std__Ios_Iostate__S_failbit: std__Ios_Iostate = 4;
pub fn operator_bitand_135(mut a: std__Ios_Iostate, mut b: std__Ios_Iostate) -> std__Ios_Iostate {
    return ((a as i32) & (b as i32)) as std__Ios_Iostate;
}
pub fn operator_bitor_74(mut a: std__Ios_Iostate, mut b: std__Ios_Iostate) -> std__Ios_Iostate {
    return ((a as i32) | (b as i32)) as std__Ios_Iostate;
}
pub fn operator_bitor_assign_136(
    a: LvalueRef<std__Ios_Iostate>,
    mut b: std__Ios_Iostate,
) -> LvalueRef<Const<std__Ios_Iostate>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitor_74(a.read(), b) } }, (a).clone()) {
            (__tmp_59, __tmp_58) => {
                __tmp_58.write(__tmp_59);
                __tmp_58
            }
        },
    );
}
pub type std__Ios_Seekdir = i32;
pub const std__Ios_Seekdir__S_beg: std__Ios_Seekdir = 0;
pub const std__Ios_Seekdir__S_cur: std__Ios_Seekdir = 1;
pub const std__Ios_Seekdir__S_end: std__Ios_Seekdir = 2;
pub type std_io_errc = i32;
pub const std_io_errc_stream: std_io_errc = 1;
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_iostream_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_iostream_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_iostream_category>(
            c"St28__cpp2rust_iostream_category",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_iostream_category>(offset_of_field!(
                std___cpp2rust_iostream_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_iostream_category>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_iostream_category>(offset_of_field!(
                std___cpp2rust_iostream_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_iostream_category>(offset_of_field!(
                std___cpp2rust_iostream_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_iostream_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_iostream_category>(
                    offset_of_field!(std___cpp2rust_iostream_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_iostream_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_iostream_category>(
                        offset_of_field!(std___cpp2rust_iostream_category, __base),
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
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_iostream_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_iostream_category>>,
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
impl std___cpp2rust_iostream_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_iostream_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_iostream_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_iostream_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_iostream_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"iostream");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (if code == (std_io_errc_stream as i32) {
                Ptr::<i8>::from_string_literal(b"iostream error")
            } else {
                Ptr::<i8>::from_string_literal(b"Unknown error")
            })
            .to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_iostream_category::__VTABLE_0));
    }
}
pub fn iostream_category_137() -> LvalueRef<Const<std_error_category>> {
    let _ = category_138.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_138.with(|v| v.as_pointer()), __base));
}
pub fn make_error_code_123(mut code: std_io_errc) -> std_error_code {
    return {
        let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_code::constructor_2(
            __v.as_pointer(),
            code as i32,
            LvalueRef::bind(({ iostream_category_137() }).const_cast()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std___cpp2rust_stream_word {
    #[offset(0)]
    pub index: i32,
    #[offset(8)]
    pub number: i64,
    #[offset(16)]
    #[byte_size(8)]
    pub pointer: AnyPtr,
    #[offset(24)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_stream_word>,
}
thread_local!(
    pub static boolalpha_139: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_boolalpha));
);
thread_local!(
    pub static dec_140: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_dec));
);
thread_local!(
    pub static fixed_141: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_fixed));
);
thread_local!(
    pub static hex_142: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_hex));
);
thread_local!(
    pub static internal_143: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_internal));
);
thread_local!(
    pub static left_144: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_left));
);
thread_local!(
    pub static oct_145: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_oct));
);
thread_local!(
    pub static right_146: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_right));
);
thread_local!(
    pub static scientific_147: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_scientific));
);
thread_local!(
    pub static showbase_148: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showbase));
);
thread_local!(
    pub static showpoint_149: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showpoint));
);
thread_local!(
    pub static showpos_150: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showpos));
);
thread_local!(
    pub static skipws_151: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_skipws));
);
thread_local!(
    pub static unitbuf_152: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_unitbuf));
);
thread_local!(
    pub static uppercase_153: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_uppercase));
);
thread_local!(
    pub static adjustfield_154: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new({
        operator_bitor_129(
            { operator_bitor_129(std__Ios_Fmtflags__S_left, std__Ios_Fmtflags__S_right) },
            std__Ios_Fmtflags__S_internal,
        )
    }));
);
thread_local!(
    pub static basefield_155: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new({
        operator_bitor_129(
            { operator_bitor_129(std__Ios_Fmtflags__S_dec, std__Ios_Fmtflags__S_oct) },
            std__Ios_Fmtflags__S_hex,
        )
    }));
);
thread_local!(
    pub static floatfield_156: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new({
        operator_bitor_129(std__Ios_Fmtflags__S_scientific, std__Ios_Fmtflags__S_fixed)
    }));
);
thread_local!(
    pub static badbit_157: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_badbit));
);
thread_local!(
    pub static eofbit_75: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_eofbit));
);
thread_local!(
    pub static failbit_76: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_failbit));
);
thread_local!(
    pub static goodbit_158: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_goodbit));
);
thread_local!(
    pub static app_159: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_app));
);
thread_local!(
    pub static ate_160: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_ate));
);
thread_local!(
    pub static binary_161: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_bin));
);
thread_local!(
    pub static in_162: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_in));
);
thread_local!(
    pub static out_163: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_out));
);
thread_local!(
    pub static trunc_164: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_trunc));
);
thread_local!(
    pub static __noreplace_165: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_noreplace));
);
thread_local!(
    pub static beg_166: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_beg));
);
thread_local!(
    pub static cur_167: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_cur));
);
thread_local!(
    pub static end_168: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_end));
);
pub type std_ios_base_event = u32;
pub const std_ios_base_event_erase_event: std_ios_base_event = 0;
pub const std_ios_base_event_imbue_event: std_ios_base_event = 1;
pub const std_ios_base_event_copyfmt_event: std_ios_base_event = 2;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_ios_base_failure {
    #[offset(0)]
    #[byte_size(56)]
    pub __base: std_system_error,
}
impl std_ios_base_failure {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_ios_base_failure>(c"NSt8ios_base7failureE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_ios_base_failure>(offset_of_field!(
                    std_ios_base_failure,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ios_base_failure>() {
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
                .derived_ptr::<std_ios_base_failure>(offset_of_field!(
                    std_ios_base_failure,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_ios_base_failure>(offset_of_field!(
                    std_ios_base_failure,
                    __base
                ));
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
impl std_ios_base_failure {
    fn delete_virtual(__p: Ptr<std_ios_base_failure>) {
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_ios_base_failure {
    fn destroy_virtual(this: LvalueRef<std_ios_base_failure>) {
        let __p = this.as_pointer();
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_ios_base_failure {
    pub fn constructor_1(
        this: Ptr<Self>,
        message: LvalueRef<Const<Vec<i8>>>,
        code: LvalueRef<Const<std_error_code>>,
    ) {
        let message = message.const_cast();
        let code = code.const_cast();
        std_system_error::constructor_2(
            field_ptr!(this, __base),
            code.read(),
            LvalueRef::bind((message).clone()),
        );
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut message: Ptr<i8>,
        code: LvalueRef<Const<std_error_code>>,
    ) {
        let code = code.const_cast();
        std_system_error::constructor_3(field_ptr!(this, __base), code.read(), (message).clone());
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_ios_base_failure>>) {
        let _a0 = _a0.const_cast();
        std_system_error::constructor_8(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ios_base_failure>) {
        let _a0 = _a0.as_pointer();
        std_system_error::constructor_9(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct std_ios_base_Init {}
impl std_ios_base_Init {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for std_ios_base_Init {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl Default for std_ios_base_Init {
    fn default() -> Self {
        { std_ios_base_Init {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct std_ios_base___callback {
    #[offset(0)]
    #[byte_size(8)]
    pub function: FnPtr<fn(std_ios_base_event, LvalueRef<std_ios_base>, i32)>,
    #[offset(8)]
    pub index: i32,
    #[offset(16)]
    #[byte_size(8)]
    pub next: Ptr<std_ios_base___callback>,
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(64)]
pub struct std_ios_base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_ios_base_VTable>,
    #[offset(8)]
    flags_: std__Ios_Fmtflags,
    #[offset(16)]
    precision_: isize,
    #[offset(24)]
    width_: isize,
    #[offset(32)]
    state_: std__Ios_Iostate,
    #[offset(36)]
    exceptions_: std__Ios_Iostate,
    #[offset(40)]
    #[byte_size(8)]
    callbacks_: Ptr<std_ios_base___callback>,
    #[offset(48)]
    #[byte_size(8)]
    words_: Ptr<std___cpp2rust_stream_word>,
    #[offset(56)]
    #[byte_size(8)]
    locale_: std_locale,
}
pub struct std_ios_base_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_ios_base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_ios_base>),
    pub __destroy: fn(Ptr<std_ios_base>),
}
impl std_ios_base {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_ios_base>(c"St8ios_base"),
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
    };
}
impl std_ios_base {
    fn delete_virtual(__p: Ptr<std_ios_base>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_ios_base {
    fn destroy_virtual(this: LvalueRef<std_ios_base>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_ios_base {
    pub fn flags_4(this: LvalueRef<Const<Self>>) -> std__Ios_Fmtflags {
        let this = this.const_cast();
        return field!(this, flags_).read();
    }
    pub fn flags_5(this: LvalueRef<Self>, mut flags: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
        let this = this.as_pointer();
        let mut old: std__Ios_Fmtflags = field!(this, flags_).read();
        field!(this, flags_).write(flags);
        return old;
    }
    pub fn setf_6(this: LvalueRef<Self>, mut flags: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
        let this = this.as_pointer();
        let mut old: std__Ios_Fmtflags = field!(this, flags_).read();
        operator_bitor_assign_131(LvalueRef::bind(field_ptr!(this, flags_)), flags);
        return old;
    }
    pub fn setf_7(
        this: LvalueRef<Self>,
        mut flags: std__Ios_Fmtflags,
        mut mask: std__Ios_Fmtflags,
    ) -> std__Ios_Fmtflags {
        let this = this.as_pointer();
        let mut old: std__Ios_Fmtflags = field!(this, flags_).read();
        let __rhs = {
            operator_bitor_129(
                { operator_bitand_128(field!(this, flags_).read(), { operator_bitnot_130(mask) }) },
                { operator_bitand_128(flags, mask) },
            )
        };
        field!(this, flags_).write(__rhs);
        return old;
    }
    pub fn unsetf(this: LvalueRef<Self>, mut mask: std__Ios_Fmtflags) {
        let this = this.as_pointer();
        operator_bitand_assign_132(LvalueRef::bind(field_ptr!(this, flags_)), {
            operator_bitnot_130(mask)
        });
    }
    pub fn precision_9(this: LvalueRef<Const<Self>>) -> isize {
        let this = this.const_cast();
        return field!(this, precision_).read();
    }
    pub fn precision_10(this: LvalueRef<Self>, mut precision: isize) -> isize {
        let this = this.as_pointer();
        let mut old: isize = field!(this, precision_).read();
        field!(this, precision_).write(precision);
        return old;
    }
    pub fn width_11(this: LvalueRef<Const<Self>>) -> isize {
        let this = this.const_cast();
        return field!(this, width_).read();
    }
    pub fn width_12(this: LvalueRef<Self>, mut width: isize) -> isize {
        let this = this.as_pointer();
        let mut old: isize = field!(this, width_).read();
        field!(this, width_).write(width);
        return old;
    }
    pub fn sync_with_stdio(mut sync: bool) -> bool {
        let mut old: bool = synced_169.with(|rc| *rc.borrow());
        synced_169.with(|rc| *rc.borrow_mut() = sync);
        return old;
    }
    pub fn imbue(
        this: LvalueRef<Self>,
        __return: Ptr<std_locale>,
        loc: LvalueRef<Const<std_locale>>,
    ) {
        let this = this.as_pointer();
        let loc = loc.const_cast();
        let old: Ptr<std_locale> = __return.clone();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind(field_ptr!(this, locale_)));
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_locale::copy_assign(
            LvalueRef::bind(field_ptr!(this, locale_)),
            LvalueRef::bind((loc).clone()),
        );
        {
            std_ios_base::__notify(
                LvalueRef::bind(this.clone()),
                std_ios_base_event_imbue_event,
            )
        };
        _returned_old.release();
        return;
    }
    pub fn getloc(this: LvalueRef<Const<Self>>, __return: Ptr<std_locale>) {
        let this = this.const_cast();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind(field_ptr!(this, locale_)));
        return;
    }
    pub fn _M_getloc(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_locale>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, locale_));
    }
    pub fn xalloc() -> i32 {
        return (*next_170.with(Value::clone).borrow_mut()).postfix_inc();
    }
    pub fn iword(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<i64> {
        let this = this.as_pointer();
        let word: Ptr<std___cpp2rust_stream_word> =
            ({ std_ios_base::__word(LvalueRef::bind(this.clone()), index) }).as_pointer();
        {
            std_ios_base::__check_word(LvalueRef::bind(this.clone()), index)
        };
        return LvalueRef::bind(field_ptr!(word, number));
    }
    pub fn pword(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<AnyPtr> {
        let this = this.as_pointer();
        let word: Ptr<std___cpp2rust_stream_word> =
            ({ std_ios_base::__word(LvalueRef::bind(this.clone()), index) }).as_pointer();
        {
            std_ios_base::__check_word(LvalueRef::bind(this.clone()), index)
        };
        return LvalueRef::bind(field_ptr!(word, pointer));
    }
    pub fn register_callback(
        this: LvalueRef<Self>,
        mut function: FnPtr<fn(std_ios_base_event, LvalueRef<std_ios_base>, i32)>,
        mut index: i32,
    ) {
        let this = this.as_pointer();
        field!(this, callbacks_).write(Ptr::alloc(std_ios_base___callback {
            function: (function).clone(),
            index: index,
            next: field!(this, callbacks_).cloned(),
        }));
    }
    fn constructor_2(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_ios_base::__VTABLE_0));
        field!(this, flags_)
            .write({ operator_bitor_129(4096 as std__Ios_Fmtflags, 2 as std__Ios_Fmtflags) });
        field!(this, precision_).write(6_isize);
        field!(this, width_).write(0_isize);
        field!(this, state_).write(0 as std__Ios_Iostate);
        field!(this, exceptions_).write(0 as std__Ios_Iostate);
        field!(this, callbacks_).write(Ptr::<std_ios_base___callback>::null());
        field!(this, words_).write(Ptr::<std___cpp2rust_stream_word>::null());
        std_locale::constructor_1(field_ptr!(this, locale_));
    }
    fn __notify(this: LvalueRef<Self>, mut event: std_ios_base_event) {
        let this = this.as_pointer();
        {
            let mut it: Ptr<std_ios_base___callback> = field!(this, callbacks_).cloned();
            'loop_: while !((it).is_null()) {
                'for_body: {
                    {
                        field!(it, function).cloned().call(
                            event,
                            LvalueRef::bind((this).clone()),
                            field!(it, index).read(),
                        )
                    };
                }
                it = field!(it, next).cloned();
            }
        }
    }
    fn __forget(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while !((field!(this, callbacks_).cloned()).is_null()) {
            let mut next: Ptr<std_ios_base___callback> =
                field!(field!(this, callbacks_).cloned(), next).cloned();
            field!(this, callbacks_).cloned().delete();
            field!(this, callbacks_).write((next).clone());
        }
        'loop_: while !((field!(this, words_).cloned()).is_null()) {
            let mut next: Ptr<std___cpp2rust_stream_word> =
                field!(field!(this, words_).cloned(), next).cloned();
            field!(this, words_).cloned().delete();
            field!(this, words_).write((next).clone());
        }
    }
    fn __check_word(this: LvalueRef<Self>, mut index: i32) {
        let this = this.as_pointer();
        if (index < 0) || (index == 2147483647) {
            let word: Ptr<std___cpp2rust_stream_word> =
                ({ std_ios_base::__word(LvalueRef::bind(this.clone()), index) }).as_pointer();
            field!(word, number).write(0_i64);
            field!(word, pointer).write(AnyPtr::default());
            operator_bitor_assign_136(
                LvalueRef::bind(field_ptr!(this, state_)),
                1 as std__Ios_Iostate,
            );
            if ({ operator_bitand_135(field!(this, exceptions_).read(), 1 as std__Ios_Iostate) })
                != 0
            {
                {
                    temporary!(__tmp_60: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ::libcc2rs::throw(
                        {
                            let __p = Ptr::alloc(
                                <std_ios_base_failure as ZeroInitialization>::zero_init(),
                            );
                            std_ios_base_failure::constructor_2(
                                __p.clone(),
                                Ptr::<i8>::from_string_literal(b"ios_base::iword"),
                                LvalueRef::bind(temporary!(
                                    __tmp_60,
                                    std_error_code::constructor_3_1(
                                        __tmp_60.as_pointer(),
                                        std_io_errc_stream
                                    )
                                )),
                            );
                            __p
                        },
                        "failure",
                        [
                            ("NSt8ios_base7failureE", |__p| Box::new(__p)),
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
        }
    }
    fn __word(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<std___cpp2rust_stream_word> {
        let this = this.as_pointer();
        {
            let mut it: Ptr<std___cpp2rust_stream_word> = field!(this, words_).cloned();
            'loop_: while !((it).is_null()) {
                'for_body: {
                    if { field!(it, index).read() } == { index } {
                        return LvalueRef::bind(it);
                    }
                }
                it = field!(it, next).cloned();
            }
        }
        field!(this, words_).write(Ptr::alloc(std___cpp2rust_stream_word {
            index: index,
            number: 0_i64,
            pointer: AnyPtr::default(),
            next: field!(this, words_).cloned(),
        }));
        return LvalueRef::bind(field!(this, words_).cloned());
    }
    fn __copy_format(this: LvalueRef<Self>, other: LvalueRef<Const<std_ios_base>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            std_ios_base::__forget(LvalueRef::bind(this.clone()))
        };
        let mut last: Ptr<Ptr<std_ios_base___callback>> = field_ptr!(this, callbacks_);
        {
            let mut it: Ptr<std_ios_base___callback> = field!(other, callbacks_).cloned();
            'loop_: while !((it).is_null()) {
                'for_body: {
                    last.write(Ptr::alloc(std_ios_base___callback {
                        function: field!(it, function).cloned(),
                        index: field!(it, index).read(),
                        next: Ptr::<std_ios_base___callback>::null(),
                    }));
                    last = field_ptr!(last.read(), next);
                }
                it = field!(it, next).cloned();
            }
        }
        {
            let mut it: Ptr<std___cpp2rust_stream_word> = field!(other, words_).cloned();
            'loop_: while !((it).is_null()) {
                'for_body: {
                    let word: Ptr<std___cpp2rust_stream_word> = ({
                        std_ios_base::__word(
                            LvalueRef::bind(this.clone()),
                            field!(it, index).read(),
                        )
                    })
                    .as_pointer();
                    field!(word, number).write(field!(it, number).read());
                    field!(word, pointer).write(field!(it, pointer).cloned());
                }
                it = field!(it, next).cloned();
            }
        }
        field!(this, flags_).write(field!(other, flags_).read());
        field!(this, precision_).write(field!(other, precision_).read());
        field!(this, width_).write(field!(other, width_).read());
        std_locale::copy_assign(
            LvalueRef::bind(field_ptr!(this, locale_)),
            LvalueRef::bind(field_ptr!(other, locale_)),
        );
    }
    fn __swap_format(this: LvalueRef<Self>, other: LvalueRef<std_ios_base>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, flags_)).bind_lvalue(),
            (field_ptr!(other, flags_)).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, precision_)).reinterpret_cast::<i64>()).bind_lvalue(),
            ((field_ptr!(other, precision_)).reinterpret_cast::<i64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, width_)).reinterpret_cast::<i64>()).bind_lvalue(),
            ((field_ptr!(other, width_)).reinterpret_cast::<i64>()).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, state_)).bind_lvalue(),
            (field_ptr!(other, state_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, exceptions_)).bind_lvalue(),
            (field_ptr!(other, exceptions_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, callbacks_)).bind_lvalue(),
            (field_ptr!(other, callbacks_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, words_)).bind_lvalue(),
            (field_ptr!(other, words_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, locale_)).bind_lvalue(),
            (field_ptr!(other, locale_)).bind_lvalue(),
        );
    }
}
impl Destructible for std_ios_base {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_ios_base::__VTABLE_0));
        {
            std_ios_base::__notify(
                LvalueRef::bind(this.clone()),
                std_ios_base_event_erase_event,
            )
        };
        {
            std_ios_base::__forget(LvalueRef::bind(this.clone()))
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, locale_)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
thread_local!(
    static category_138: Value<std___cpp2rust_iostream_category> = {
        let __static: Value<std___cpp2rust_iostream_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_iostream_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_iostream_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_138.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static synced_169: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    static next_170: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits, CppRecord, MoveAssignable)]
#[byte_size(64)]
pub struct std_basic_streambuf_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_basic_streambuf_char__std_char_traits_char___VTable>,
    #[offset(8)]
    #[byte_size(8)]
    eback_: Ptr<i8>,
    #[offset(16)]
    #[byte_size(8)]
    gptr_: Ptr<i8>,
    #[offset(24)]
    #[byte_size(8)]
    egptr_: Ptr<i8>,
    #[offset(32)]
    #[byte_size(8)]
    pbase_: Ptr<i8>,
    #[offset(40)]
    #[byte_size(8)]
    pptr_: Ptr<i8>,
    #[offset(48)]
    #[byte_size(8)]
    epptr_: Ptr<i8>,
    #[offset(56)]
    #[byte_size(8)]
    locale_: std_locale,
}
pub struct std_basic_streambuf_char__std_char_traits_char___VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std_basic_streambuf_char__std_char_traits_char__>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_basic_streambuf_char__std_char_traits_char__>),
    pub __destroy: fn(Ptr<std_basic_streambuf_char__std_char_traits_char__>),
    pub imbue: fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        LvalueRef<Const<std_locale>>,
    ),
    pub setbuf: fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        Ptr<i8>,
        isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    pub seekoff: fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        i64,
        std__Ios_Seekdir,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub seekpos: fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        std_fpos___mbstate_t_,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub sync: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub showmanyc: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> isize,
    pub xsgetn:
        fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, Ptr<i8>, isize) -> isize,
    pub underflow: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub uflow: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub pbackfail: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, i32) -> i32,
    pub xsputn:
        fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, Ptr<i8>, isize) -> isize,
    pub overflow: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, i32) -> i32,
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<std_basic_streambuf_char__std_char_traits_char__>(
                c"St15basic_streambufIcSt11char_traitsIcEE",
            ),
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
            imbue: |__this, __a0| {
                std_basic_streambuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::setbuf(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| {
                std_basic_streambuf_char__std_char_traits_char__::seekoff(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::seekpos(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::sync(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            showmanyc: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::showmanyc(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            xsgetn: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::xsgetn(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::underflow(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            uflow: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::uflow(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            pbackfail: |__this, __a0| {
                std_basic_streambuf_char__std_char_traits_char__::pbackfail(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::xsputn(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| {
                std_basic_streambuf_char__std_char_traits_char__::overflow(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
        };
    pub fn imbue_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: LvalueRef<Const<std_locale>>,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().imbue;
        __f(this, __a0)
    }
    pub fn setbuf_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().setbuf;
        __f(this, __a0, __a1)
    }
    pub fn seekoff_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().seekoff;
        __f(this, __a0, __a1, __a2)
    }
    pub fn seekpos_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().seekpos;
        __f(this, __a0, __a1)
    }
    pub fn sync_virtual(this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().sync;
        __f(this)
    }
    pub fn showmanyc_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().showmanyc;
        __f(this)
    }
    pub fn xsgetn_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().xsgetn;
        __f(this, __a0, __a1)
    }
    pub fn underflow_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().underflow;
        __f(this)
    }
    pub fn uflow_virtual(this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().uflow;
        __f(this)
    }
    pub fn pbackfail_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i32,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().pbackfail;
        __f(this, __a0)
    }
    pub fn xsputn_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().xsputn;
        __f(this, __a0, __a1)
    }
    pub fn overflow_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i32,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().overflow;
        __f(this, __a0)
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_streambuf_char__std_char_traits_char__>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    pub fn pubsync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return {
            std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(
                this.clone(),
            ))
        };
    }
    pub fn snextc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if {
            temporary!(__tmp_61: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_62: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_61 = Rc::new(RefCell::new({
                        std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                            this.clone(),
                        ))
                    }))
                );
                temporary!(__tmp_62 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32)));
                char_traits_eq_int_type_72(
                    LvalueRef::bind(__tmp_61.as_pointer()),
                    LvalueRef::bind(__tmp_62.as_pointer()),
                )
            }
        } {
            ({ char_traits_eof_71() }) as i32
        } else {
            {
                std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                    this.clone(),
                ))
            }
        };
    }
    pub fn sbumpc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if { field!(this, gptr_).cloned() } != { field!(this, egptr_).cloned() } {
            let mut c: i32 =
                ({ char_traits_to_int_type_171(LvalueRef::bind(field!(this, gptr_).cloned())) })
                    as i32;
            field!(this, gptr_).with_mut(|__v| {
                __v.prefix_inc();
            });
            return c;
        }
        return {
            std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(LvalueRef::bind(
                this.clone(),
            ))
        };
    }
    pub fn sgetc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if { field!(this, gptr_).cloned() } != { field!(this, egptr_).cloned() } {
            ({ char_traits_to_int_type_171(LvalueRef::bind(field!(this, gptr_).cloned())) }) as i32
        } else {
            {
                std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(
                    LvalueRef::bind(this.clone()),
                )
            }
        };
    }
    pub fn sputc(this: LvalueRef<Self>, c: i8) -> i32 {
        let this = this.as_pointer();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        if { field!(this, pptr_).cloned() } != { field!(this, epptr_).cloned() } {
            field!(this, pptr_).cloned().write({ *c.borrow() });
            field!(this, pptr_).with_mut(|__v| {
                __v.prefix_inc();
            });
            return ({ char_traits_to_int_type_171(LvalueRef::bind(c.as_pointer())) }) as i32;
        }
        return {
            std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
                LvalueRef::bind(this.clone()),
                ({ char_traits_to_int_type_171(LvalueRef::bind(c.as_pointer())) }) as i32,
            )
        };
    }
    pub fn sputn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        return {
            std_basic_streambuf_char__std_char_traits_char__::xsputn_virtual(
                LvalueRef::bind(this.clone()),
                chars,
                n,
            )
        };
    }
    fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, eback_).write(Ptr::<i8>::null());
        field!(this, gptr_).write(Ptr::<i8>::null());
        field!(this, egptr_).write(Ptr::<i8>::null());
        field!(this, pbase_).write(Ptr::<i8>::null());
        field!(this, pptr_).write(Ptr::<i8>::null());
        field!(this, epptr_).write(Ptr::<i8>::null());
        std_locale::constructor_1(field_ptr!(this, locale_));
    }
    fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_basic_streambuf_char__std_char_traits_char__>>,
    ) {
        let other = other.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, eback_).write(field!(other, eback_).cloned());
        field!(this, gptr_).write(field!(other, gptr_).cloned());
        field!(this, egptr_).write(field!(other, egptr_).cloned());
        field!(this, pbase_).write(field!(other, pbase_).cloned());
        field!(this, pptr_).write(field!(other, pptr_).cloned());
        field!(this, epptr_).write(field!(other, epptr_).cloned());
        std_locale::constructor_2(
            field_ptr!(this, locale_),
            LvalueRef::bind(field_ptr!(other, locale_)),
        );
    }
    fn imbue(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_locale>>) {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
    }
    fn setbuf(
        this: LvalueRef<Self>,
        mut _a0: Ptr<i8>,
        mut _a1: isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return (this).clone();
    }
    fn seekoff(
        this: LvalueRef<Self>,
        mut _a0: i64,
        mut _a1: std__Ios_Seekdir,
        mut _a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_fpos___mbstate_t_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn seekpos(
        this: LvalueRef<Self>,
        mut _a0: std_fpos___mbstate_t_,
        mut _a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_fpos___mbstate_t_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 0;
    }
    fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_pointer();
        return 0_isize;
    }
    fn xsgetn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut read: isize = 0_isize;
        'loop_: while read < n {
            let mut available: isize =
                (field!(this, egptr_).cloned() - field!(this, gptr_).cloned()) as i64 as isize;
            if available > 0_isize {
                let mut count: isize = if available < (n - read) {
                    available
                } else {
                    n - read
                };
                {
                    char_traits_copy_172(
                        chars.offset((read) as isize),
                        field!(this, gptr_).cloned(),
                        count as usize,
                    )
                };
                {
                    let _ptr = field!(this, gptr_);
                    _ptr.write(_ptr.read() + count)
                };
                read += count;
                continue 'loop_;
            }
            let c: Value<i32> = Rc::new(RefCell::new({
                std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(LvalueRef::bind(
                    this.clone(),
                ))
            }));
            if {
                temporary!(__tmp_63: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_63 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32)));
                    char_traits_eq_int_type_72(
                        LvalueRef::bind(c.as_pointer()),
                        LvalueRef::bind(__tmp_63.as_pointer()),
                    )
                }
            } {
                break;
            }
            let __rhs = ({ char_traits_to_char_type_73(LvalueRef::bind(c.as_pointer())) }) as i8;
            elem!(chars, read).write(__rhs);
            read.prefix_inc();
        }
        return read;
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_71() }) as i32;
    }
    fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if {
            temporary!(__tmp_64: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_65: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_64 = Rc::new(RefCell::new({
                        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(
                            LvalueRef::bind(this.clone()),
                        )
                    }))
                );
                temporary!(__tmp_65 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32)));
                char_traits_eq_int_type_72(
                    LvalueRef::bind(__tmp_64.as_pointer()),
                    LvalueRef::bind(__tmp_65.as_pointer()),
                )
            }
        } {
            return ({ char_traits_eof_71() }) as i32;
        }
        let mut c: i32 =
            ({ char_traits_to_int_type_171(LvalueRef::bind(field!(this, gptr_).cloned())) }) as i32;
        field!(this, gptr_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return c;
    }
    fn pbackfail(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_71() }) as i32;
    }
    fn xsputn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut written: isize = 0_isize;
        'loop_: while written < n {
            let mut available: isize =
                (field!(this, epptr_).cloned() - field!(this, pptr_).cloned()) as i64 as isize;
            if available > 0_isize {
                let mut count: isize = if available < (n - written) {
                    available
                } else {
                    n - written
                };
                {
                    char_traits_copy_172(
                        field!(this, pptr_).cloned(),
                        chars.offset((written) as isize),
                        count as usize,
                    )
                };
                {
                    let _ptr = field!(this, pptr_);
                    _ptr.write(_ptr.read() + count)
                };
                written += count;
                continue 'loop_;
            }
            if {
                temporary!(__tmp_66: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_67: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_66 = Rc::new(RefCell::new({
                            std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
                                LvalueRef::bind(this.clone()),
                                ({
                                    char_traits_to_int_type_171(LvalueRef::bind(
                                        chars.offset((written) as isize),
                                    ))
                                }) as i32,
                            )
                        }))
                    );
                    temporary!(__tmp_67 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32)));
                    char_traits_eq_int_type_72(
                        LvalueRef::bind(__tmp_66.as_pointer()),
                        LvalueRef::bind(__tmp_67.as_pointer()),
                    )
                }
            } {
                break;
            }
            written.prefix_inc();
        }
        return written;
    }
    fn overflow(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_71() }) as i32;
    }
}
impl Destructible for std_basic_streambuf_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, locale_)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl CopyAssignable for std_basic_streambuf_char__std_char_traits_char__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_streambuf_char__std_char_traits_char__>>,
    ) -> LvalueRef<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        field!(this, eback_).write(field!(other, eback_).cloned());
        field!(this, gptr_).write(field!(other, gptr_).cloned());
        field!(this, egptr_).write(field!(other, egptr_).cloned());
        field!(this, pbase_).write(field!(other, pbase_).cloned());
        field!(this, pptr_).write(field!(other, pptr_).cloned());
        field!(this, epptr_).write(field!(other, epptr_).cloned());
        std_locale::copy_assign(
            LvalueRef::bind(field_ptr!(this, locale_)),
            LvalueRef::bind(field_ptr!(other, locale_)),
        );
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits, CppRecord, MoveAssignable)]
#[byte_size(64)]
pub struct std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable>,
    #[offset(8)]
    #[byte_size(8)]
    eback_: Ptr<i32>,
    #[offset(16)]
    #[byte_size(8)]
    gptr_: Ptr<i32>,
    #[offset(24)]
    #[byte_size(8)]
    egptr_: Ptr<i32>,
    #[offset(32)]
    #[byte_size(8)]
    pbase_: Ptr<i32>,
    #[offset(40)]
    #[byte_size(8)]
    pptr_: Ptr<i32>,
    #[offset(48)]
    #[byte_size(8)]
    epptr_: Ptr<i32>,
    #[offset(56)]
    #[byte_size(8)]
    locale_: std_locale,
}
pub struct std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>),
    pub __destroy: fn(Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>),
    pub imbue: fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        LvalueRef<Const<std_locale>>,
    ),
    pub setbuf: fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        Ptr<i32>,
        isize,
    ) -> Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    pub seekoff: fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        i64,
        std__Ios_Seekdir,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub seekpos: fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        std_fpos___mbstate_t_,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub sync: fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) -> i32,
    pub showmanyc: fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) -> isize,
    pub xsgetn: fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        Ptr<i32>,
        isize,
    ) -> isize,
    pub underflow: fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) -> u32,
    pub uflow: fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) -> u32,
    pub pbackfail:
        fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>, u32) -> u32,
    pub xsputn: fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        Ptr<i32>,
        isize,
    ) -> isize,
    pub overflow: fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>, u32) -> u32,
}
impl std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable =
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable {
            __type: TypeInfo::of::<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>(
                c"St15basic_streambufIwSt11char_traitsIwEE",
            ),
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
            imbue: |__this, __a0| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::imbue(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::setbuf(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::seekoff(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::seekpos(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sync(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            showmanyc: |__this| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::showmanyc(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            xsgetn: |__this, __a0, __a1| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::xsgetn(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::underflow(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            uflow: |__this| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::uflow(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            pbackfail: |__this, __a0| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pbackfail(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::xsputn(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
        };
    pub fn imbue_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: LvalueRef<Const<std_locale>>,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().imbue;
        __f(this, __a0)
    }
    pub fn setbuf_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: Ptr<i32>,
        __a1: isize,
    ) -> Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().setbuf;
        __f(this, __a0, __a1)
    }
    pub fn seekoff_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().seekoff;
        __f(this, __a0, __a1, __a2)
    }
    pub fn seekpos_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().seekpos;
        __f(this, __a0, __a1)
    }
    pub fn sync_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().sync;
        __f(this)
    }
    pub fn showmanyc_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().showmanyc;
        __f(this)
    }
    pub fn xsgetn_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: Ptr<i32>,
        __a1: isize,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().xsgetn;
        __f(this, __a0, __a1)
    }
    pub fn underflow_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) -> u32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().underflow;
        __f(this)
    }
    pub fn uflow_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) -> u32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().uflow;
        __f(this)
    }
    pub fn pbackfail_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: u32,
    ) -> u32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().pbackfail;
        __f(this, __a0)
    }
    pub fn xsputn_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: Ptr<i32>,
        __a1: isize,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().xsputn;
        __f(this, __a0, __a1)
    }
    pub fn overflow_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: u32,
    ) -> u32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().overflow;
        __f(this, __a0)
    }
}
impl std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    fn delete_virtual(__p: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    fn destroy_virtual(this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    pub fn pubsync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return {
            std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sync_virtual(LvalueRef::bind(
                this.clone(),
            ))
        };
    }
    pub fn sputc(this: LvalueRef<Self>, c: i32) -> u32 {
        let this = this.as_pointer();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        if { field!(this, pptr_).cloned() } != { field!(this, epptr_).cloned() } {
            field!(this, pptr_).cloned().write({ *c.borrow() });
            field!(this, pptr_).with_mut(|__v| {
                __v.prefix_inc();
            });
            return ({ char_traits_to_int_type_173(LvalueRef::bind(c.as_pointer())) }) as u32;
        }
        return {
            std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow_virtual(
                LvalueRef::bind(this.clone()),
                ({ char_traits_to_int_type_173(LvalueRef::bind(c.as_pointer())) }) as u32,
            )
        };
    }
    pub fn sputn(this: LvalueRef<Self>, mut chars: Ptr<i32>, mut n: isize) -> isize {
        let this = this.as_pointer();
        return {
            std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::xsputn_virtual(
                LvalueRef::bind(this.clone()),
                chars,
                n,
            )
        };
    }
    fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        field!(this, eback_).write(Ptr::<i32>::null());
        field!(this, gptr_).write(Ptr::<i32>::null());
        field!(this, egptr_).write(Ptr::<i32>::null());
        field!(this, pbase_).write(Ptr::<i32>::null());
        field!(this, pptr_).write(Ptr::<i32>::null());
        field!(this, epptr_).write(Ptr::<i32>::null());
        std_locale::constructor_1(field_ptr!(this, locale_));
    }
    fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>>,
    ) {
        let other = other.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        field!(this, eback_).write(field!(other, eback_).cloned());
        field!(this, gptr_).write(field!(other, gptr_).cloned());
        field!(this, egptr_).write(field!(other, egptr_).cloned());
        field!(this, pbase_).write(field!(other, pbase_).cloned());
        field!(this, pptr_).write(field!(other, pptr_).cloned());
        field!(this, epptr_).write(field!(other, epptr_).cloned());
        std_locale::constructor_2(
            field_ptr!(this, locale_),
            LvalueRef::bind(field_ptr!(other, locale_)),
        );
    }
    fn imbue(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_locale>>) {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
    }
    fn setbuf(
        this: LvalueRef<Self>,
        mut _a0: Ptr<i32>,
        mut _a1: isize,
    ) -> Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_pointer();
        return (this).clone();
    }
    fn seekoff(
        this: LvalueRef<Self>,
        mut _a0: i64,
        mut _a1: std__Ios_Seekdir,
        mut _a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_fpos___mbstate_t_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn seekpos(
        this: LvalueRef<Self>,
        mut _a0: std_fpos___mbstate_t_,
        mut _a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_fpos___mbstate_t_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 0;
    }
    fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_pointer();
        return 0_isize;
    }
    fn xsgetn(this: LvalueRef<Self>, mut chars: Ptr<i32>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut read: isize = 0_isize;
        'loop_: while read < n {
            let mut available: isize =
                (field!(this, egptr_).cloned() - field!(this, gptr_).cloned()) as i64 as isize;
            if available > 0_isize {
                let mut count: isize = if available < (n - read) {
                    available
                } else {
                    n - read
                };
                {
                    char_traits_copy_174(
                        chars.offset((read) as isize),
                        field!(this, gptr_).cloned(),
                        count as usize,
                    )
                };
                {
                    let _ptr = field!(this, gptr_);
                    _ptr.write(_ptr.read() + count)
                };
                read += count;
                continue 'loop_;
            }
            let c: Value<u32> = Rc::new(RefCell::new({
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::uflow_virtual(
                    LvalueRef::bind(this.clone()),
                )
            }));
            if {
                temporary!(__tmp_68: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_68 = Rc::new(RefCell::new(({ char_traits_eof_175() }) as u32))
                    );
                    char_traits_eq_int_type_176(
                        LvalueRef::bind(c.as_pointer()),
                        LvalueRef::bind(__tmp_68.as_pointer()),
                    )
                }
            } {
                break;
            }
            let __rhs = ({ char_traits_to_char_type_177(LvalueRef::bind(c.as_pointer())) }) as i32;
            elem!(chars, read).write(__rhs);
            read.prefix_inc();
        }
        return read;
    }
    fn underflow(this: LvalueRef<Self>) -> u32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_175() }) as u32;
    }
    fn uflow(this: LvalueRef<Self>) -> u32 {
        let this = this.as_pointer();
        if {
            temporary!(__tmp_69: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_70: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_69 = Rc::new(RefCell::new({
                        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::underflow_virtual(
                            LvalueRef::bind(this.clone()),
                        )
                    }))
                );
                temporary!(__tmp_70 = Rc::new(RefCell::new(({ char_traits_eof_175() }) as u32)));
                char_traits_eq_int_type_176(
                    LvalueRef::bind(__tmp_69.as_pointer()),
                    LvalueRef::bind(__tmp_70.as_pointer()),
                )
            }
        } {
            return ({ char_traits_eof_175() }) as u32;
        }
        let mut c: u32 =
            ({ char_traits_to_int_type_173(LvalueRef::bind(field!(this, gptr_).cloned())) }) as u32;
        field!(this, gptr_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return c;
    }
    fn pbackfail(this: LvalueRef<Self>, mut _a0: u32) -> u32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_175() }) as u32;
    }
    fn xsputn(this: LvalueRef<Self>, mut chars: Ptr<i32>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut written: isize = 0_isize;
        'loop_: while written < n {
            let mut available: isize =
                (field!(this, epptr_).cloned() - field!(this, pptr_).cloned()) as i64 as isize;
            if available > 0_isize {
                let mut count: isize = if available < (n - written) {
                    available
                } else {
                    n - written
                };
                {
                    char_traits_copy_174(
                        field!(this, pptr_).cloned(),
                        chars.offset((written) as isize),
                        count as usize,
                    )
                };
                {
                    let _ptr = field!(this, pptr_);
                    _ptr.write(_ptr.read() + count)
                };
                written += count;
                continue 'loop_;
            }
            if {
                temporary!(__tmp_71: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_72: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_71 = Rc::new(RefCell::new({
                            std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow_virtual(
                                LvalueRef::bind(this.clone()),
                                ({
                                    char_traits_to_int_type_173(LvalueRef::bind(
                                        chars.offset((written) as isize),
                                    ))
                                }) as u32,
                            )
                        }))
                    );
                    temporary!(
                        __tmp_72 = Rc::new(RefCell::new(({ char_traits_eof_175() }) as u32))
                    );
                    char_traits_eq_int_type_176(
                        LvalueRef::bind(__tmp_71.as_pointer()),
                        LvalueRef::bind(__tmp_72.as_pointer()),
                    )
                }
            } {
                break;
            }
            written.prefix_inc();
        }
        return written;
    }
    fn overflow(this: LvalueRef<Self>, mut _a0: u32) -> u32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_175() }) as u32;
    }
}
impl Destructible for std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, locale_)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl CopyAssignable for std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        field!(this, eback_).write(field!(other, eback_).cloned());
        field!(this, gptr_).write(field!(other, gptr_).cloned());
        field!(this, egptr_).write(field!(other, egptr_).cloned());
        field!(this, pbase_).write(field!(other, pbase_).cloned());
        field!(this, pptr_).write(field!(other, pptr_).cloned());
        field!(this, epptr_).write(field!(other, epptr_).cloned());
        std_locale::copy_assign(
            LvalueRef::bind(field_ptr!(this, locale_)),
            LvalueRef::bind(field_ptr!(other, locale_)),
        );
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits, CppRecord, MoveAssignable)]
#[byte_size(64)]
pub struct std_basic_streambuf_char__Tr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_basic_streambuf_char__Tr__VTable>,
    #[offset(8)]
    #[byte_size(8)]
    eback_: Ptr<i8>,
    #[offset(16)]
    #[byte_size(8)]
    gptr_: Ptr<i8>,
    #[offset(24)]
    #[byte_size(8)]
    egptr_: Ptr<i8>,
    #[offset(32)]
    #[byte_size(8)]
    pbase_: Ptr<i8>,
    #[offset(40)]
    #[byte_size(8)]
    pptr_: Ptr<i8>,
    #[offset(48)]
    #[byte_size(8)]
    epptr_: Ptr<i8>,
    #[offset(56)]
    #[byte_size(8)]
    locale_: std_locale,
}
pub struct std_basic_streambuf_char__Tr__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std_basic_streambuf_char__Tr_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_basic_streambuf_char__Tr_>),
    pub __destroy: fn(Ptr<std_basic_streambuf_char__Tr_>),
    pub imbue: fn(LvalueRef<std_basic_streambuf_char__Tr_>, LvalueRef<Const<std_locale>>),
    pub setbuf: fn(
        LvalueRef<std_basic_streambuf_char__Tr_>,
        Ptr<i8>,
        isize,
    ) -> Ptr<std_basic_streambuf_char__Tr_>,
    pub seekoff: fn(
        LvalueRef<std_basic_streambuf_char__Tr_>,
        i64,
        std__Ios_Seekdir,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub seekpos: fn(
        LvalueRef<std_basic_streambuf_char__Tr_>,
        std_fpos___mbstate_t_,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub sync: fn(LvalueRef<std_basic_streambuf_char__Tr_>) -> i32,
    pub showmanyc: fn(LvalueRef<std_basic_streambuf_char__Tr_>) -> isize,
    pub xsgetn: fn(LvalueRef<std_basic_streambuf_char__Tr_>, Ptr<i8>, isize) -> isize,
    pub underflow: fn(LvalueRef<std_basic_streambuf_char__Tr_>) -> i32,
    pub uflow: fn(LvalueRef<std_basic_streambuf_char__Tr_>) -> i32,
    pub pbackfail: fn(LvalueRef<std_basic_streambuf_char__Tr_>, i32) -> i32,
    pub xsputn: fn(LvalueRef<std_basic_streambuf_char__Tr_>, Ptr<i8>, isize) -> isize,
    pub overflow: fn(LvalueRef<std_basic_streambuf_char__Tr_>, i32) -> i32,
}
impl std_basic_streambuf_char__Tr_ {
    const __VTABLE_0: std_basic_streambuf_char__Tr__VTable = std_basic_streambuf_char__Tr__VTable {
        __type: TypeInfo::of::<std_basic_streambuf_char__Tr_>(c"St15basic_streambufIc2TrE"),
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
        imbue: |__this, __a0| {
            std_basic_streambuf_char__Tr_::imbue(LvalueRef::bind(__this.as_pointer()), __a0)
        },
        setbuf: |__this, __a0, __a1| {
            std_basic_streambuf_char__Tr_::setbuf(LvalueRef::bind(__this.as_pointer()), __a0, __a1)
        },
        seekoff: |__this, __a0, __a1, __a2| {
            std_basic_streambuf_char__Tr_::seekoff(
                LvalueRef::bind(__this.as_pointer()),
                __a0,
                __a1,
                __a2,
            )
        },
        seekpos: |__this, __a0, __a1| {
            std_basic_streambuf_char__Tr_::seekpos(LvalueRef::bind(__this.as_pointer()), __a0, __a1)
        },
        sync: |__this| std_basic_streambuf_char__Tr_::sync(LvalueRef::bind(__this.as_pointer())),
        showmanyc: |__this| {
            std_basic_streambuf_char__Tr_::showmanyc(LvalueRef::bind(__this.as_pointer()))
        },
        xsgetn: |__this, __a0, __a1| {
            std_basic_streambuf_char__Tr_::xsgetn(LvalueRef::bind(__this.as_pointer()), __a0, __a1)
        },
        underflow: |__this| {
            std_basic_streambuf_char__Tr_::underflow(LvalueRef::bind(__this.as_pointer()))
        },
        uflow: |__this| std_basic_streambuf_char__Tr_::uflow(LvalueRef::bind(__this.as_pointer())),
        pbackfail: |__this, __a0| {
            std_basic_streambuf_char__Tr_::pbackfail(LvalueRef::bind(__this.as_pointer()), __a0)
        },
        xsputn: |__this, __a0, __a1| {
            std_basic_streambuf_char__Tr_::xsputn(LvalueRef::bind(__this.as_pointer()), __a0, __a1)
        },
        overflow: |__this, __a0| {
            std_basic_streambuf_char__Tr_::overflow(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn imbue_virtual(
        this: LvalueRef<std_basic_streambuf_char__Tr_>,
        __a0: LvalueRef<Const<std_locale>>,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().imbue;
        __f(this, __a0)
    }
    pub fn setbuf_virtual(
        this: LvalueRef<std_basic_streambuf_char__Tr_>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> Ptr<std_basic_streambuf_char__Tr_> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().setbuf;
        __f(this, __a0, __a1)
    }
    pub fn seekoff_virtual(
        this: LvalueRef<std_basic_streambuf_char__Tr_>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().seekoff;
        __f(this, __a0, __a1, __a2)
    }
    pub fn seekpos_virtual(
        this: LvalueRef<std_basic_streambuf_char__Tr_>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().seekpos;
        __f(this, __a0, __a1)
    }
    pub fn sync_virtual(this: LvalueRef<std_basic_streambuf_char__Tr_>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().sync;
        __f(this)
    }
    pub fn showmanyc_virtual(this: LvalueRef<std_basic_streambuf_char__Tr_>) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().showmanyc;
        __f(this)
    }
    pub fn xsgetn_virtual(
        this: LvalueRef<std_basic_streambuf_char__Tr_>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().xsgetn;
        __f(this, __a0, __a1)
    }
    pub fn underflow_virtual(this: LvalueRef<std_basic_streambuf_char__Tr_>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().underflow;
        __f(this)
    }
    pub fn uflow_virtual(this: LvalueRef<std_basic_streambuf_char__Tr_>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().uflow;
        __f(this)
    }
    pub fn pbackfail_virtual(this: LvalueRef<std_basic_streambuf_char__Tr_>, __a0: i32) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().pbackfail;
        __f(this, __a0)
    }
    pub fn xsputn_virtual(
        this: LvalueRef<std_basic_streambuf_char__Tr_>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().xsputn;
        __f(this, __a0, __a1)
    }
    pub fn overflow_virtual(this: LvalueRef<std_basic_streambuf_char__Tr_>, __a0: i32) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().overflow;
        __f(this, __a0)
    }
}
impl std_basic_streambuf_char__Tr_ {
    fn delete_virtual(__p: Ptr<std_basic_streambuf_char__Tr_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_streambuf_char__Tr_ {
    fn destroy_virtual(this: LvalueRef<std_basic_streambuf_char__Tr_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_streambuf_char__Tr_ {
    pub fn pubsync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return { std_basic_streambuf_char__Tr_::sync_virtual(LvalueRef::bind(this.clone())) };
    }
    pub fn snextc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if {
            temporary!(__tmp_73: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_74: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_73 = Rc::new(RefCell::new({
                        std_basic_streambuf_char__Tr_::sbumpc(LvalueRef::bind(this.clone()))
                    }))
                );
                temporary!(__tmp_74 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32)));
                char_traits_eq_int_type_72(
                    LvalueRef::bind(__tmp_73.as_pointer()),
                    LvalueRef::bind(__tmp_74.as_pointer()),
                )
            }
        } {
            ({ char_traits_eof_71() }) as i32
        } else {
            { std_basic_streambuf_char__Tr_::sgetc(LvalueRef::bind(this.clone())) }
        };
    }
    pub fn sbumpc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if { field!(this, gptr_).cloned() } != { field!(this, egptr_).cloned() } {
            let mut c: i32 =
                ({ char_traits_to_int_type_171(LvalueRef::bind(field!(this, gptr_).cloned())) })
                    as i32;
            field!(this, gptr_).with_mut(|__v| {
                __v.prefix_inc();
            });
            return c;
        }
        return { std_basic_streambuf_char__Tr_::uflow_virtual(LvalueRef::bind(this.clone())) };
    }
    pub fn sgetc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if { field!(this, gptr_).cloned() } != { field!(this, egptr_).cloned() } {
            ({ char_traits_to_int_type_171(LvalueRef::bind(field!(this, gptr_).cloned())) }) as i32
        } else {
            { std_basic_streambuf_char__Tr_::underflow_virtual(LvalueRef::bind(this.clone())) }
        };
    }
    pub fn sputc(this: LvalueRef<Self>, c: i8) -> i32 {
        let this = this.as_pointer();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        if { field!(this, pptr_).cloned() } != { field!(this, epptr_).cloned() } {
            field!(this, pptr_).cloned().write({ *c.borrow() });
            field!(this, pptr_).with_mut(|__v| {
                __v.prefix_inc();
            });
            return ({ char_traits_to_int_type_171(LvalueRef::bind(c.as_pointer())) }) as i32;
        }
        return {
            std_basic_streambuf_char__Tr_::overflow_virtual(
                LvalueRef::bind(this.clone()),
                ({ char_traits_to_int_type_171(LvalueRef::bind(c.as_pointer())) }) as i32,
            )
        };
    }
    pub fn sputn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        return {
            std_basic_streambuf_char__Tr_::xsputn_virtual(LvalueRef::bind(this.clone()), chars, n)
        };
    }
    fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_basic_streambuf_char__Tr_::__VTABLE_0));
        field!(this, eback_).write(Ptr::<i8>::null());
        field!(this, gptr_).write(Ptr::<i8>::null());
        field!(this, egptr_).write(Ptr::<i8>::null());
        field!(this, pbase_).write(Ptr::<i8>::null());
        field!(this, pptr_).write(Ptr::<i8>::null());
        field!(this, epptr_).write(Ptr::<i8>::null());
        std_locale::constructor_1(field_ptr!(this, locale_));
    }
    fn eback(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, eback_).cloned();
    }
    fn gptr(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, gptr_).cloned();
    }
    fn egptr(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, egptr_).cloned();
    }
    fn gbump(this: LvalueRef<Self>, mut n: i32) {
        let this = this.as_pointer();
        {
            let _ptr = field!(this, gptr_);
            _ptr.write(_ptr.read() + n)
        };
    }
    fn setg(this: LvalueRef<Self>, mut begin: Ptr<i8>, mut next: Ptr<i8>, mut end: Ptr<i8>) {
        let this = this.as_pointer();
        field!(this, eback_).write((begin).clone());
        field!(this, gptr_).write((next).clone());
        field!(this, egptr_).write((end).clone());
    }
    fn pbase(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, pbase_).cloned();
    }
    fn pptr(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, pptr_).cloned();
    }
    fn epptr(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, epptr_).cloned();
    }
    fn pbump(this: LvalueRef<Self>, mut n: i32) {
        let this = this.as_pointer();
        {
            let _ptr = field!(this, pptr_);
            _ptr.write(_ptr.read() + n)
        };
    }
    fn setp(this: LvalueRef<Self>, mut begin: Ptr<i8>, mut end: Ptr<i8>) {
        let this = this.as_pointer();
        field!(this, pbase_).write((begin).clone());
        field!(this, pptr_).write((begin).clone());
        field!(this, epptr_).write((end).clone());
    }
    fn imbue(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_locale>>) {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
    }
    fn setbuf(
        this: LvalueRef<Self>,
        mut _a0: Ptr<i8>,
        mut _a1: isize,
    ) -> Ptr<std_basic_streambuf_char__Tr_> {
        let this = this.as_pointer();
        return (this).clone();
    }
    fn seekoff(
        this: LvalueRef<Self>,
        mut _a0: i64,
        mut _a1: std__Ios_Seekdir,
        mut _a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_fpos___mbstate_t_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn seekpos(
        this: LvalueRef<Self>,
        mut _a0: std_fpos___mbstate_t_,
        mut _a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_fpos___mbstate_t_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 0;
    }
    fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_pointer();
        return 0_isize;
    }
    fn xsgetn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut read: isize = 0_isize;
        'loop_: while read < n {
            let mut available: isize =
                (field!(this, egptr_).cloned() - field!(this, gptr_).cloned()) as i64 as isize;
            if available > 0_isize {
                let mut count: isize = if available < (n - read) {
                    available
                } else {
                    n - read
                };
                {
                    char_traits_copy_172(
                        chars.offset((read) as isize),
                        field!(this, gptr_).cloned(),
                        count as usize,
                    )
                };
                {
                    let _ptr = field!(this, gptr_);
                    _ptr.write(_ptr.read() + count)
                };
                read += count;
                continue 'loop_;
            }
            let c: Value<i32> = Rc::new(RefCell::new({
                std_basic_streambuf_char__Tr_::uflow_virtual(LvalueRef::bind(this.clone()))
            }));
            if {
                temporary!(__tmp_75: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_75 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32)));
                    char_traits_eq_int_type_72(
                        LvalueRef::bind(c.as_pointer()),
                        LvalueRef::bind(__tmp_75.as_pointer()),
                    )
                }
            } {
                break;
            }
            let __rhs = ({ char_traits_to_char_type_73(LvalueRef::bind(c.as_pointer())) }) as i8;
            elem!(chars, read).write(__rhs);
            read.prefix_inc();
        }
        return read;
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_71() }) as i32;
    }
    fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if {
            temporary!(__tmp_76: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_77: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_76 = Rc::new(RefCell::new({
                        std_basic_streambuf_char__Tr_::underflow_virtual(LvalueRef::bind(
                            this.clone(),
                        ))
                    }))
                );
                temporary!(__tmp_77 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32)));
                char_traits_eq_int_type_72(
                    LvalueRef::bind(__tmp_76.as_pointer()),
                    LvalueRef::bind(__tmp_77.as_pointer()),
                )
            }
        } {
            return ({ char_traits_eof_71() }) as i32;
        }
        let mut c: i32 =
            ({ char_traits_to_int_type_171(LvalueRef::bind(field!(this, gptr_).cloned())) }) as i32;
        field!(this, gptr_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return c;
    }
    fn pbackfail(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_71() }) as i32;
    }
    fn xsputn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut written: isize = 0_isize;
        'loop_: while written < n {
            let mut available: isize =
                (field!(this, epptr_).cloned() - field!(this, pptr_).cloned()) as i64 as isize;
            if available > 0_isize {
                let mut count: isize = if available < (n - written) {
                    available
                } else {
                    n - written
                };
                {
                    char_traits_copy_172(
                        field!(this, pptr_).cloned(),
                        chars.offset((written) as isize),
                        count as usize,
                    )
                };
                {
                    let _ptr = field!(this, pptr_);
                    _ptr.write(_ptr.read() + count)
                };
                written += count;
                continue 'loop_;
            }
            if {
                temporary!(__tmp_78: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_79: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_78 = Rc::new(RefCell::new({
                            std_basic_streambuf_char__Tr_::overflow_virtual(
                                LvalueRef::bind(this.clone()),
                                ({
                                    char_traits_to_int_type_171(LvalueRef::bind(
                                        chars.offset((written) as isize),
                                    ))
                                }) as i32,
                            )
                        }))
                    );
                    temporary!(__tmp_79 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32)));
                    char_traits_eq_int_type_72(
                        LvalueRef::bind(__tmp_78.as_pointer()),
                        LvalueRef::bind(__tmp_79.as_pointer()),
                    )
                }
            } {
                break;
            }
            written.prefix_inc();
        }
        return written;
    }
    fn overflow(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_71() }) as i32;
    }
}
impl Destructible for std_basic_streambuf_char__Tr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_basic_streambuf_char__Tr_::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, locale_)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
thread_local!(
    pub static upper_178: Value<u16> = Rc::new(RefCell::new((1 << 8) as u16));
);
thread_local!(
    pub static lower_179: Value<u16> = Rc::new(RefCell::new((1 << 9) as u16));
);
thread_local!(
    pub static alpha_180: Value<u16> = Rc::new(RefCell::new((1 << 10) as u16));
);
thread_local!(
    pub static digit_181: Value<u16> = Rc::new(RefCell::new((1 << 11) as u16));
);
thread_local!(
    pub static xdigit_182: Value<u16> = Rc::new(RefCell::new((1 << 12) as u16));
);
thread_local!(
    pub static space_183: Value<u16> = Rc::new(RefCell::new((1 << 13) as u16));
);
thread_local!(
    pub static print_184: Value<u16> = Rc::new(RefCell::new((1 << 14) as u16));
);
thread_local!(
    pub static graph_185: Value<u16> =
        Rc::new(RefCell::new((((1 << 10) | (1 << 11)) | (1 << 2)) as u16));
);
thread_local!(
    pub static cntrl_186: Value<u16> = Rc::new(RefCell::new((1 << 1) as u16));
);
thread_local!(
    pub static punct_187: Value<u16> = Rc::new(RefCell::new((1 << 2) as u16));
);
thread_local!(
    pub static alnum_188: Value<u16> = Rc::new(RefCell::new(((1 << 10) | (1 << 11)) as u16));
);
thread_local!(
    pub static blank_189: Value<u16> = Rc::new(RefCell::new(1_u16));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ctype_base {}
impl std_ctype_base {
    pub fn __classic_mask(mut c: i32) -> u16 {
        if (c >= (('a' as i8) as i32)) && (c <= (('z' as i8) as i32)) {
            return (((((512 as u16) as i32) | ((1024 as u16) as i32)) | ((16384 as u16) as i32))
                | (if c <= (('f' as i8) as i32) {
                    (4096 as u16) as i32
                } else {
                    0
                })) as u16;
        }
        if (c >= (('A' as i8) as i32)) && (c <= (('Z' as i8) as i32)) {
            return (((((256 as u16) as i32) | ((1024 as u16) as i32)) | ((16384 as u16) as i32))
                | (if c <= (('F' as i8) as i32) {
                    (4096 as u16) as i32
                } else {
                    0
                })) as u16;
        }
        if (c >= (('0' as i8) as i32)) && (c <= (('9' as i8) as i32)) {
            return ((((2048 as u16) as i32) | ((4096 as u16) as i32)) | ((16384 as u16) as i32))
                as u16;
        }
        if c == ((' ' as i8) as i32) {
            return ((((8192 as u16) as i32) | ((1 as u16) as i32)) | ((16384 as u16) as i32))
                as u16;
        }
        if c == (('\t' as i8) as i32) {
            return ((((8192 as u16) as i32) | ((1 as u16) as i32)) | ((2 as u16) as i32)) as u16;
        }
        if (c >= (('\n' as i8) as i32)) && (c <= (('\r' as i8) as i32)) {
            return (((8192 as u16) as i32) | ((2 as u16) as i32)) as u16;
        }
        if ((c >= 0) && (c < ((' ' as i8) as i32))) || (c == 127) {
            return 2 as u16;
        }
        return if (c > ((' ' as i8) as i32)) && (c < 127) {
            (((4 as u16) as i32) | ((16384 as u16) as i32)) as u16
        } else {
            0_u16
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(512)]
pub struct std___cpp2rust_ctype_table {
    #[offset(0)]
    #[byte_size(512)]
    #[array_len(256)]
    pub masks: Box<[u16]>,
}
impl std___cpp2rust_ctype_table {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, masks).write((0..256).map(|_| 0_u16).collect::<Box<[u16]>>());
        {
            let mut c: i32 = 0;
            'loop_: while c < 256 {
                'for_body: {
                    let __rhs = { std_ctype_base::__classic_mask(c) };
                    array_elem!(this, masks, c).write(__rhs);
                }
                c.prefix_inc();
            }
        }
    }
    pub fn use_c_library(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut c: i32 = 0;
            'loop_: while c < 256 {
                'for_body: {
                    let mut mask: i32 = 0;
                    mask |= if libcc2rs::ctype::isupper(c) != 0 {
                        (256 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::islower(c) != 0 {
                        (512 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isalpha(c) != 0 {
                        (1024 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isdigit(c) != 0 {
                        (2048 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isxdigit(c) != 0 {
                        (4096 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isspace(c) != 0 {
                        (8192 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isprint(c) != 0 {
                        (16384 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::iscntrl(c) != 0 {
                        (2 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::ispunct(c) != 0 {
                        (4 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isblank(c) != 0 {
                        (1 as u16) as i32
                    } else {
                        0
                    };
                    array_elem!(this, masks, c).write(mask as u16);
                }
                c.prefix_inc();
            }
        }
    }
}
thread_local!(
    pub static table_size_190: Value<usize> = Rc::new(RefCell::new(256_usize));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct std_ctype_char_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_locale_facet,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_1: std_ctype_base,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_ctype_char__VTable>,
    #[offset(16)]
    #[byte_size(8)]
    table_: Ptr<u16>,
    #[offset(24)]
    #[byte_size(8)]
    owned_: Ptr<u16>,
}
pub struct std_ctype_char__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_ctype_char_>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub do_toupper_17: fn(LvalueRef<Const<std_ctype_char_>>, i8) -> i8,
    pub do_toupper_18: fn(LvalueRef<Const<std_ctype_char_>>, Ptr<i8>, Ptr<i8>) -> Ptr<i8>,
    pub do_tolower_19: fn(LvalueRef<Const<std_ctype_char_>>, i8) -> i8,
    pub do_tolower_20: fn(LvalueRef<Const<std_ctype_char_>>, Ptr<i8>, Ptr<i8>) -> Ptr<i8>,
    pub do_widen_21: fn(LvalueRef<Const<std_ctype_char_>>, i8) -> i8,
    pub do_widen_22: fn(LvalueRef<Const<std_ctype_char_>>, Ptr<i8>, Ptr<i8>, Ptr<i8>) -> Ptr<i8>,
    pub do_narrow_23: fn(LvalueRef<Const<std_ctype_char_>>, i8, i8) -> i8,
    pub do_narrow_24:
        fn(LvalueRef<Const<std_ctype_char_>>, Ptr<i8>, Ptr<i8>, i8, Ptr<i8>) -> Ptr<i8>,
}
impl std_ctype_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_ctype_char_>(c"St5ctypeIcE"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_char_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_ctype_char__VTable = std_ctype_char__VTable {
        __type: TypeInfo::of::<std_ctype_char_>(c"St5ctypeIcE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        do_toupper_17: |__this, __a0| {
            std_ctype_char_::do_toupper_17(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_toupper_18: |__this, __a0, __a1| {
            std_ctype_char_::do_toupper_18(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_tolower_19: |__this, __a0| {
            std_ctype_char_::do_tolower_19(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_tolower_20: |__this, __a0, __a1| {
            std_ctype_char_::do_tolower_20(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_widen_21: |__this, __a0| {
            std_ctype_char_::do_widen_21(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_widen_22: |__this, __a0, __a1, __a2| {
            std_ctype_char_::do_widen_22(LvalueRef::bind(__this.const_cast()), __a0, __a1, __a2)
        },
        do_narrow_23: |__this, __a0, __a1| {
            std_ctype_char_::do_narrow_23(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_narrow_24: |__this, __a0, __a1, __a2, __a3| {
            std_ctype_char_::do_narrow_24(
                LvalueRef::bind(__this.const_cast()),
                __a0,
                __a1,
                __a2,
                __a3,
            )
        },
    };
    pub fn do_toupper_17_virtual(this: LvalueRef<Const<std_ctype_char_>>, __a0: i8) -> i8 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_toupper_17;
        __f(this, __a0)
    }
    pub fn do_toupper_18_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: Ptr<i8>,
        __a1: Ptr<i8>,
    ) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_toupper_18;
        __f(this, __a0, __a1)
    }
    pub fn do_tolower_19_virtual(this: LvalueRef<Const<std_ctype_char_>>, __a0: i8) -> i8 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_tolower_19;
        __f(this, __a0)
    }
    pub fn do_tolower_20_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: Ptr<i8>,
        __a1: Ptr<i8>,
    ) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_tolower_20;
        __f(this, __a0, __a1)
    }
    pub fn do_widen_21_virtual(this: LvalueRef<Const<std_ctype_char_>>, __a0: i8) -> i8 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_widen_21;
        __f(this, __a0)
    }
    pub fn do_widen_22_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: Ptr<i8>,
        __a1: Ptr<i8>,
        __a2: Ptr<i8>,
    ) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_widen_22;
        __f(this, __a0, __a1, __a2)
    }
    pub fn do_narrow_23_virtual(this: LvalueRef<Const<std_ctype_char_>>, __a0: i8, __a1: i8) -> i8 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_narrow_23;
        __f(this, __a0, __a1)
    }
    pub fn do_narrow_24_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: Ptr<i8>,
        __a1: Ptr<i8>,
        __a2: i8,
        __a3: Ptr<i8>,
    ) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_narrow_24;
        __f(this, __a0, __a1, __a2, __a3)
    }
}
impl std_ctype_char_ {
    fn delete_virtual(__p: Ptr<std_ctype_char_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_ctype_char_ {
    fn destroy_virtual(this: LvalueRef<std_ctype_char_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_ctype_char_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut table: Ptr<u16>,
        mut del: bool,
        mut references: usize,
    ) {
        std_locale_facet::constructor_2(field_ptr!(this, __base), references);
        field!(this, __base_1).write(<std_ctype_base>::default());
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_1));
        field!(this, table_).write(if !((table).is_null()) {
            (table).clone()
        } else {
            { std_ctype_char_::classic_table() }
        });
        field!(this, owned_).write(if (!((table).is_null())) && (del) {
            (table).clone()
        } else {
            Ptr::<u16>::null()
        });
    }
    pub fn is_2(this: LvalueRef<Const<Self>>, mut kinds: u16, mut c: i8) -> bool {
        let this = this.const_cast();
        return ({ (elem!(field!(this, table_).cloned(), c as u8).read()) as i32 } & {
            kinds as i32
        }) != 0;
    }
    pub fn is_3(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut kinds: Ptr<u16>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                kinds.write(elem!(field!(this, table_).cloned(), (begin.read()) as u8).read());
                kinds.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    pub fn scan_is(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while ({ (begin).clone() } != { (end).clone() })
            && (!({ std_ctype_char_::is_2(LvalueRef::bind(this.clone()), kinds, begin.read()) }))
        {
            begin.prefix_inc();
        }
        return begin;
    }
    pub fn scan_not(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while ({ (begin).clone() } != { (end).clone() })
            && ({ std_ctype_char_::is_2(LvalueRef::bind(this.clone()), kinds, begin.read()) })
        {
            begin.prefix_inc();
        }
        return begin;
    }
    pub fn toupper_6(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return { std_ctype_char_::do_toupper_17_virtual(LvalueRef::bind(this.clone()), c) };
    }
    pub fn toupper_7(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            std_ctype_char_::do_toupper_18_virtual(LvalueRef::bind(this.clone()), begin, end)
        };
    }
    pub fn tolower_8(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return { std_ctype_char_::do_tolower_19_virtual(LvalueRef::bind(this.clone()), c) };
    }
    pub fn tolower_9(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            std_ctype_char_::do_tolower_20_virtual(LvalueRef::bind(this.clone()), begin, end)
        };
    }
    pub fn widen_10(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return { std_ctype_char_::do_widen_21_virtual(LvalueRef::bind(this.clone()), c) };
    }
    pub fn widen_11(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut to: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            std_ctype_char_::do_widen_22_virtual(LvalueRef::bind(this.clone()), begin, end, to)
        };
    }
    pub fn narrow_12(this: LvalueRef<Const<Self>>, mut c: i8, mut other: i8) -> i8 {
        let this = this.const_cast();
        return { std_ctype_char_::do_narrow_23_virtual(LvalueRef::bind(this.clone()), c, other) };
    }
    pub fn narrow_13(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut other: i8,
        mut to: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            std_ctype_char_::do_narrow_24_virtual(
                LvalueRef::bind(this.clone()),
                begin,
                end,
                other,
                to,
            )
        };
    }
    pub fn table(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return field!(this, table_).cloned();
    }
    pub fn classic_table() -> Ptr<u16> {
        let _ = table_191.with(|_| ());
        return array_field_ptr!(table_191.with(|v| v.as_pointer()), masks);
    }
    fn do_toupper_17(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return if ((c as i32) >= (('a' as i8) as i32)) && ((c as i32) <= (('z' as i8) as i32)) {
            (((c as i32) - (('a' as i8) as i32)) + (('A' as i8) as i32)) as i8
        } else {
            c
        };
    }
    fn do_toupper_18(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let __rhs = {
                    std_ctype_char_::do_toupper_17_virtual(
                        LvalueRef::bind(this.clone()),
                        begin.read(),
                    )
                };
                begin.write(__rhs);
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn do_tolower_19(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return if ((c as i32) >= (('A' as i8) as i32)) && ((c as i32) <= (('Z' as i8) as i32)) {
            (((c as i32) - (('A' as i8) as i32)) + (('a' as i8) as i32)) as i8
        } else {
            c
        };
    }
    fn do_tolower_20(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let __rhs = {
                    std_ctype_char_::do_tolower_19_virtual(
                        LvalueRef::bind(this.clone()),
                        begin.read(),
                    )
                };
                begin.write(__rhs);
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn do_widen_21(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return c;
    }
    fn do_widen_22(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut to: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let __rhs = {
                    std_ctype_char_::do_widen_21_virtual(
                        LvalueRef::bind(this.clone()),
                        begin.read(),
                    )
                };
                to.write(__rhs);
                to.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn do_narrow_23(this: LvalueRef<Const<Self>>, mut c: i8, mut _a1: i8) -> i8 {
        let this = this.const_cast();
        return c;
    }
    fn do_narrow_24(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut other: i8,
        mut to: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let __rhs = {
                    std_ctype_char_::do_narrow_23_virtual(
                        LvalueRef::bind(this.clone()),
                        begin.read(),
                        other,
                    )
                };
                to.write(__rhs);
                to.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn __use_table(this: LvalueRef<Self>, mut table: Ptr<u16>) {
        let this = this.as_pointer();
        field!(this, table_).write((table).clone());
    }
}
impl Destructible for std_ctype_char_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_1));
        if !((field!(this, owned_).cloned()).is_null()) {
            field!(this, owned_).cloned().delete();
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(48)]
pub struct std_ctype_wchar_t_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_locale_facet,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_1: std_ctype_base,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_ctype_wchar_t__VTable>,
    #[offset(16)]
    #[byte_size(32)]
    name_: Vec<i8>,
}
pub struct std_ctype_wchar_t__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_ctype_wchar_t_>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub do_is_16: fn(LvalueRef<Const<std_ctype_wchar_t_>>, u16, i32) -> bool,
    pub do_is_17:
        fn(LvalueRef<Const<std_ctype_wchar_t_>>, Ptr<i32>, Ptr<i32>, Ptr<u16>) -> Ptr<i32>,
    pub do_scan_is: fn(LvalueRef<Const<std_ctype_wchar_t_>>, u16, Ptr<i32>, Ptr<i32>) -> Ptr<i32>,
    pub do_scan_not: fn(LvalueRef<Const<std_ctype_wchar_t_>>, u16, Ptr<i32>, Ptr<i32>) -> Ptr<i32>,
    pub do_toupper_20: fn(LvalueRef<Const<std_ctype_wchar_t_>>, i32) -> i32,
    pub do_toupper_21: fn(LvalueRef<Const<std_ctype_wchar_t_>>, Ptr<i32>, Ptr<i32>) -> Ptr<i32>,
    pub do_tolower_22: fn(LvalueRef<Const<std_ctype_wchar_t_>>, i32) -> i32,
    pub do_tolower_23: fn(LvalueRef<Const<std_ctype_wchar_t_>>, Ptr<i32>, Ptr<i32>) -> Ptr<i32>,
    pub do_widen_24: fn(LvalueRef<Const<std_ctype_wchar_t_>>, i8) -> i32,
    pub do_widen_25:
        fn(LvalueRef<Const<std_ctype_wchar_t_>>, Ptr<i8>, Ptr<i8>, Ptr<i32>) -> Ptr<i8>,
    pub do_narrow_26: fn(LvalueRef<Const<std_ctype_wchar_t_>>, i32, i8) -> i8,
    pub do_narrow_27:
        fn(LvalueRef<Const<std_ctype_wchar_t_>>, Ptr<i32>, Ptr<i32>, i8, Ptr<i8>) -> Ptr<i32>,
}
impl std_ctype_wchar_t_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_ctype_wchar_t_>(c"St5ctypeIwE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_ctype_wchar_t_>(offset_of_field!(std_ctype_wchar_t_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_wchar_t_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_ctype_wchar_t_>(offset_of_field!(std_ctype_wchar_t_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_ctype_wchar_t_>(offset_of_field!(std_ctype_wchar_t_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_ctype_wchar_t__VTable = std_ctype_wchar_t__VTable {
        __type: TypeInfo::of::<std_ctype_wchar_t_>(c"St5ctypeIwE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        do_is_16: |__this, __a0, __a1| {
            std_ctype_wchar_t_::do_is_16(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_is_17: |__this, __a0, __a1, __a2| {
            std_ctype_wchar_t_::do_is_17(LvalueRef::bind(__this.const_cast()), __a0, __a1, __a2)
        },
        do_scan_is: |__this, __a0, __a1, __a2| {
            std_ctype_wchar_t_::do_scan_is(LvalueRef::bind(__this.const_cast()), __a0, __a1, __a2)
        },
        do_scan_not: |__this, __a0, __a1, __a2| {
            std_ctype_wchar_t_::do_scan_not(LvalueRef::bind(__this.const_cast()), __a0, __a1, __a2)
        },
        do_toupper_20: |__this, __a0| {
            std_ctype_wchar_t_::do_toupper_20(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_toupper_21: |__this, __a0, __a1| {
            std_ctype_wchar_t_::do_toupper_21(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_tolower_22: |__this, __a0| {
            std_ctype_wchar_t_::do_tolower_22(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_tolower_23: |__this, __a0, __a1| {
            std_ctype_wchar_t_::do_tolower_23(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_widen_24: |__this, __a0| {
            std_ctype_wchar_t_::do_widen_24(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_widen_25: |__this, __a0, __a1, __a2| {
            std_ctype_wchar_t_::do_widen_25(LvalueRef::bind(__this.const_cast()), __a0, __a1, __a2)
        },
        do_narrow_26: |__this, __a0, __a1| {
            std_ctype_wchar_t_::do_narrow_26(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_narrow_27: |__this, __a0, __a1, __a2, __a3| {
            std_ctype_wchar_t_::do_narrow_27(
                LvalueRef::bind(__this.const_cast()),
                __a0,
                __a1,
                __a2,
                __a3,
            )
        },
    };
    pub fn do_is_16_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: u16,
        __a1: i32,
    ) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_is_16;
        __f(this, __a0, __a1)
    }
    pub fn do_is_17_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: Ptr<i32>,
        __a1: Ptr<i32>,
        __a2: Ptr<u16>,
    ) -> Ptr<i32> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_is_17;
        __f(this, __a0, __a1, __a2)
    }
    pub fn do_scan_is_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: u16,
        __a1: Ptr<i32>,
        __a2: Ptr<i32>,
    ) -> Ptr<i32> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_scan_is;
        __f(this, __a0, __a1, __a2)
    }
    pub fn do_scan_not_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: u16,
        __a1: Ptr<i32>,
        __a2: Ptr<i32>,
    ) -> Ptr<i32> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_scan_not;
        __f(this, __a0, __a1, __a2)
    }
    pub fn do_toupper_20_virtual(this: LvalueRef<Const<std_ctype_wchar_t_>>, __a0: i32) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_toupper_20;
        __f(this, __a0)
    }
    pub fn do_toupper_21_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: Ptr<i32>,
        __a1: Ptr<i32>,
    ) -> Ptr<i32> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_toupper_21;
        __f(this, __a0, __a1)
    }
    pub fn do_tolower_22_virtual(this: LvalueRef<Const<std_ctype_wchar_t_>>, __a0: i32) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_tolower_22;
        __f(this, __a0)
    }
    pub fn do_tolower_23_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: Ptr<i32>,
        __a1: Ptr<i32>,
    ) -> Ptr<i32> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_tolower_23;
        __f(this, __a0, __a1)
    }
    pub fn do_widen_24_virtual(this: LvalueRef<Const<std_ctype_wchar_t_>>, __a0: i8) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_widen_24;
        __f(this, __a0)
    }
    pub fn do_widen_25_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: Ptr<i8>,
        __a1: Ptr<i8>,
        __a2: Ptr<i32>,
    ) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_widen_25;
        __f(this, __a0, __a1, __a2)
    }
    pub fn do_narrow_26_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: i32,
        __a1: i8,
    ) -> i8 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_narrow_26;
        __f(this, __a0, __a1)
    }
    pub fn do_narrow_27_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: Ptr<i32>,
        __a1: Ptr<i32>,
        __a2: i8,
        __a3: Ptr<i8>,
    ) -> Ptr<i32> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_narrow_27;
        __f(this, __a0, __a1, __a2, __a3)
    }
}
impl std_ctype_wchar_t_ {
    fn delete_virtual(__p: Ptr<std_ctype_wchar_t_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_ctype_wchar_t_ {
    fn destroy_virtual(this: LvalueRef<std_ctype_wchar_t_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_ctype_wchar_t_ {
    pub fn constructor_1(this: Ptr<Self>, mut references: usize) {
        std_locale_facet::constructor_2(field_ptr!(this, __base), references);
        field!(this, __base_1).write(<std_ctype_base>::default());
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_ctype_wchar_t_::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&std_ctype_wchar_t_::__VTABLE_1));
        field!(this, name_).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn is_2(this: LvalueRef<Const<Self>>, mut kinds: u16, mut c: i32) -> bool {
        let this = this.const_cast();
        return { std_ctype_wchar_t_::do_is_16_virtual(LvalueRef::bind(this.clone()), kinds, c) };
    }
    pub fn is_3(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i32>,
        mut end: Ptr<i32>,
        mut kinds: Ptr<u16>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_ctype_wchar_t_::do_is_17_virtual(LvalueRef::bind(this.clone()), begin, end, kinds)
        };
    }
    pub fn scan_is(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: Ptr<i32>,
        mut end: Ptr<i32>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_ctype_wchar_t_::do_scan_is_virtual(LvalueRef::bind(this.clone()), kinds, begin, end)
        };
    }
    pub fn scan_not(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: Ptr<i32>,
        mut end: Ptr<i32>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_ctype_wchar_t_::do_scan_not_virtual(
                LvalueRef::bind(this.clone()),
                kinds,
                begin,
                end,
            )
        };
    }
    pub fn toupper_6(this: LvalueRef<Const<Self>>, mut c: i32) -> i32 {
        let this = this.const_cast();
        return { std_ctype_wchar_t_::do_toupper_20_virtual(LvalueRef::bind(this.clone()), c) };
    }
    pub fn toupper_7(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i32>,
        mut end: Ptr<i32>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_ctype_wchar_t_::do_toupper_21_virtual(LvalueRef::bind(this.clone()), begin, end)
        };
    }
    pub fn tolower_8(this: LvalueRef<Const<Self>>, mut c: i32) -> i32 {
        let this = this.const_cast();
        return { std_ctype_wchar_t_::do_tolower_22_virtual(LvalueRef::bind(this.clone()), c) };
    }
    pub fn tolower_9(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i32>,
        mut end: Ptr<i32>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_ctype_wchar_t_::do_tolower_23_virtual(LvalueRef::bind(this.clone()), begin, end)
        };
    }
    pub fn widen_10(this: LvalueRef<Const<Self>>, mut c: i8) -> i32 {
        let this = this.const_cast();
        return { std_ctype_wchar_t_::do_widen_24_virtual(LvalueRef::bind(this.clone()), c) };
    }
    pub fn widen_11(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut to: Ptr<i32>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            std_ctype_wchar_t_::do_widen_25_virtual(LvalueRef::bind(this.clone()), begin, end, to)
        };
    }
    pub fn narrow_12(this: LvalueRef<Const<Self>>, mut c: i32, mut other: i8) -> i8 {
        let this = this.const_cast();
        return {
            std_ctype_wchar_t_::do_narrow_26_virtual(LvalueRef::bind(this.clone()), c, other)
        };
    }
    pub fn narrow_13(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i32>,
        mut end: Ptr<i32>,
        mut other: i8,
        mut to: Ptr<i8>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_ctype_wchar_t_::do_narrow_27_virtual(
                LvalueRef::bind(this.clone()),
                begin,
                end,
                other,
                to,
            )
        };
    }
    fn constructor_2(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>, mut references: usize) {
        let name = name.const_cast();
        std_locale_facet::constructor_2(field_ptr!(this, __base), references);
        field!(this, __base_1).write(<std_ctype_base>::default());
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_ctype_wchar_t_::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&std_ctype_wchar_t_::__VTABLE_1));
        field!(this, name_).write((*name.upgrade().deref()).clone());
    }
    fn do_is_16(this: LvalueRef<Const<Self>>, mut kinds: u16, mut c: i32) -> bool {
        let this = this.const_cast();
        if ({ std_ctype_wchar_t_::__is_ascii(c) })
            || ({
                __cpp2rust_is_classic_110(LvalueRef::bind(field_ref!(this, name_).as_pointer()))
            })
        {
            return ((if { std_ctype_wchar_t_::__is_ascii(c) } {
                ({ std_ctype_base::__classic_mask(c) }) as i32
            } else {
                0
            }) & (kinds as i32))
                != 0;
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(
                0,
                LvalueRef::bind(field_ref!(this, name_).as_pointer())
            )
        );
        return (({ std_ctype_wchar_t_::__mask_of(c) }) & (kinds as i32)) != 0;
    }
    fn do_is_17(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i32>,
        mut end: Ptr<i32>,
        mut kinds: Ptr<u16>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let mut found: i32 = 0;
                {
                    let __begin3: Value<Ptr<u16>> =
                        Rc::new(RefCell::new(all_192.with(|v| v.decay())));
                    let __end3: Value<Ptr<u16>> = Rc::new(RefCell::new(
                        all_192.with(|v| v.decay()).offset((10_i64) as isize),
                    ));
                    'loop_: for _ in Iterator::new(
                        (__begin3.as_pointer()).bind_lvalue(),
                        (__end3.as_pointer()).bind_lvalue_const(),
                    ) {
                        let mut it: u16 = (*__begin3.borrow()).read();
                        found |= if {
                            std_ctype_wchar_t_::do_is_16_virtual(
                                LvalueRef::bind(this.clone()),
                                it,
                                begin.read(),
                            )
                        } {
                            it as i32
                        } else {
                            0
                        };
                    }
                }
                kinds.write(found as u16);
                kinds.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn do_scan_is(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: Ptr<i32>,
        mut end: Ptr<i32>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        'loop_: while ({ (begin).clone() } != { (end).clone() })
            && (!({
                std_ctype_wchar_t_::do_is_16_virtual(
                    LvalueRef::bind(this.clone()),
                    kinds,
                    begin.read(),
                )
            }))
        {
            begin.prefix_inc();
        }
        return begin;
    }
    fn do_scan_not(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: Ptr<i32>,
        mut end: Ptr<i32>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        'loop_: while ({ (begin).clone() } != { (end).clone() })
            && ({
                std_ctype_wchar_t_::do_is_16_virtual(
                    LvalueRef::bind(this.clone()),
                    kinds,
                    begin.read(),
                )
            })
        {
            begin.prefix_inc();
        }
        return begin;
    }
    fn do_toupper_20(this: LvalueRef<Const<Self>>, mut c: i32) -> i32 {
        let this = this.const_cast();
        if ({ std_ctype_wchar_t_::__is_ascii(c) })
            || ({
                __cpp2rust_is_classic_110(LvalueRef::bind(field_ref!(this, name_).as_pointer()))
            })
        {
            return if (c >= (97 as i32)) && (c <= (122 as i32)) {
                (c - (97 as i32)) + (65 as i32)
            } else {
                c
            };
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(
                0,
                LvalueRef::bind(field_ref!(this, name_).as_pointer())
            )
        );
        return (libcc2rs::ctype::towupper(c as u32)) as i32;
    }
    fn do_toupper_21(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i32>,
        mut end: Ptr<i32>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let __rhs = {
                    std_ctype_wchar_t_::do_toupper_20_virtual(
                        LvalueRef::bind(this.clone()),
                        begin.read(),
                    )
                };
                begin.write(__rhs);
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn do_tolower_22(this: LvalueRef<Const<Self>>, mut c: i32) -> i32 {
        let this = this.const_cast();
        if ({ std_ctype_wchar_t_::__is_ascii(c) })
            || ({
                __cpp2rust_is_classic_110(LvalueRef::bind(field_ref!(this, name_).as_pointer()))
            })
        {
            return if (c >= (65 as i32)) && (c <= (90 as i32)) {
                (c - (65 as i32)) + (97 as i32)
            } else {
                c
            };
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(
                0,
                LvalueRef::bind(field_ref!(this, name_).as_pointer())
            )
        );
        return (libcc2rs::ctype::towlower(c as u32)) as i32;
    }
    fn do_tolower_23(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i32>,
        mut end: Ptr<i32>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let __rhs = {
                    std_ctype_wchar_t_::do_tolower_22_virtual(
                        LvalueRef::bind(this.clone()),
                        begin.read(),
                    )
                };
                begin.write(__rhs);
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn do_widen_24(this: LvalueRef<Const<Self>>, mut c: i8) -> i32 {
        let this = this.const_cast();
        let mut byte: u8 = c as u8;
        if (byte as i32) < 128 {
            return byte as i32;
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(
                0,
                LvalueRef::bind(field_ref!(this, name_).as_pointer())
            )
        );
        return (libcc2rs::c_api::btowc(byte as i32)) as i32;
    }
    fn do_widen_25(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut to: Ptr<i32>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let __rhs = {
                    std_ctype_wchar_t_::do_widen_24_virtual(
                        LvalueRef::bind(this.clone()),
                        begin.read(),
                    )
                };
                to.write(__rhs);
                to.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn do_narrow_26(this: LvalueRef<Const<Self>>, mut c: i32, mut other: i8) -> i8 {
        let this = this.const_cast();
        if { std_ctype_wchar_t_::__is_ascii(c) } {
            return c as i8;
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(
                0,
                LvalueRef::bind(field_ref!(this, name_).as_pointer())
            )
        );
        let mut byte: i32 = libcc2rs::c_api::wctob(c as u32);
        return if byte == (-1_i32) { other } else { byte as i8 };
    }
    fn do_narrow_27(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i32>,
        mut end: Ptr<i32>,
        mut other: i8,
        mut to: Ptr<i8>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let __rhs = {
                    std_ctype_wchar_t_::do_narrow_26_virtual(
                        LvalueRef::bind(this.clone()),
                        begin.read(),
                        other,
                    )
                };
                to.write(__rhs);
                to.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn __is_ascii(mut c: i32) -> bool {
        return (c >= 0) && (c < 128);
    }
    fn __mask_of(mut wide: i32) -> i32 {
        let mut c: u32 = wide as u32;
        let mut mask: i32 = 0;
        mask |= if libcc2rs::ctype::iswupper(c) != 0 {
            (256 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswlower(c) != 0 {
            (512 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswalpha(c) != 0 {
            (1024 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswdigit(c) != 0 {
            (2048 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswxdigit(c) != 0 {
            (4096 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswspace(c) != 0 {
            (8192 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswprint(c) != 0 {
            (16384 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswcntrl(c) != 0 {
            (2 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswpunct(c) != 0 {
            (4 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswblank(c) != 0 {
            (1 as u16) as i32
        } else {
            0
        };
        return mask;
    }
}
impl Destructible for std_ctype_wchar_t_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_ctype_wchar_t_::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&std_ctype_wchar_t_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
thread_local!(
    pub static id_118: Value<std_locale_id> = Rc::new(RefCell::new({
        let __v: Value<std_locale_id> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_locale_id::constructor_2(
            __v.as_pointer(),
            std_locale___category { value: (1 as i32) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static id_120: Value<std_locale_id> = Rc::new(RefCell::new({
        let __v: Value<std_locale_id> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_locale_id::constructor_2(
            __v.as_pointer(),
            std_locale___category { value: (1 as i32) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(584)]
pub struct std_ctype_byname_char_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std_ctype_char_,
    #[offset(32)]
    #[byte_size(32)]
    name_: Vec<i8>,
    #[offset(64)]
    is_classic_: bool,
    #[offset(66)]
    #[byte_size(512)]
    masks_: std___cpp2rust_ctype_table,
}
impl std_ctype_byname_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_ctype_byname_char_>(c"St12ctype_bynameIcE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base))
                .derived_ptr::<std_ctype_byname_char_>(offset_of_field!(
                    std_ctype_byname_char_,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_byname_char_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_char_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base))
                .derived_ptr::<std_ctype_byname_char_>(offset_of_field!(
                    std_ctype_byname_char_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base))
                .derived_ptr::<std_ctype_byname_char_>(offset_of_field!(
                    std_ctype_byname_char_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_ctype_char__VTable = std_ctype_char__VTable {
        __type: TypeInfo::of::<std_ctype_byname_char_>(c"St12ctype_bynameIcE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_ctype_byname_char_>(offset_of_field!(
                std_ctype_byname_char_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_byname_char_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        do_toupper_17: |__this, __a0| {
            std_ctype_byname_char_::do_toupper(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<std_ctype_byname_char_>(
                    offset_of_field!(std_ctype_byname_char_, __base),
                )),
                __a0,
            )
        },
        do_toupper_18: |__this, __a0, __a1| {
            std_ctype_char_::do_toupper_18(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_tolower_19: |__this, __a0| {
            std_ctype_byname_char_::do_tolower(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<std_ctype_byname_char_>(
                    offset_of_field!(std_ctype_byname_char_, __base),
                )),
                __a0,
            )
        },
        do_tolower_20: |__this, __a0, __a1| {
            std_ctype_char_::do_tolower_20(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_widen_21: |__this, __a0| {
            std_ctype_char_::do_widen_21(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_widen_22: |__this, __a0, __a1, __a2| {
            std_ctype_char_::do_widen_22(LvalueRef::bind(__this.const_cast()), __a0, __a1, __a2)
        },
        do_narrow_23: |__this, __a0, __a1| {
            std_ctype_char_::do_narrow_23(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_narrow_24: |__this, __a0, __a1, __a2, __a3| {
            std_ctype_char_::do_narrow_24(
                LvalueRef::bind(__this.const_cast()),
                __a0,
                __a1,
                __a2,
                __a3,
            )
        },
    };
    pub fn do_toupper_virtual(this: LvalueRef<Const<std_ctype_byname_char_>>, __a0: i8) -> i8 {
        std_ctype_char_::do_toupper_17_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn do_tolower_virtual(this: LvalueRef<Const<std_ctype_byname_char_>>, __a0: i8) -> i8 {
        std_ctype_char_::do_tolower_19_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl std_ctype_byname_char_ {
    fn delete_virtual(__p: Ptr<std_ctype_byname_char_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_ctype_byname_char_ {
    fn destroy_virtual(this: LvalueRef<std_ctype_byname_char_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_ctype_byname_char_ {
    pub fn constructor_1(this: Ptr<Self>, mut name: Ptr<i8>, mut references: usize) {
        {
            temporary!(__tmp_80: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ctype_byname_char_::constructor_2(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_80 = Rc::new(RefCell::new({
                        let mut __bytes = (name).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                references,
            )
        };
    }
    pub fn constructor_2(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>, mut references: usize) {
        let name = name.const_cast();
        std_ctype_char_::constructor_1(
            field_ptr!(this, __base),
            Ptr::<u16>::null(),
            false,
            references,
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_ctype_byname_char_::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_ctype_byname_char_::__VTABLE_1));
        field!(this, name_).write((*name.upgrade().deref()).clone());
        field!(this, is_classic_)
            .write({ __cpp2rust_is_classic_110(LvalueRef::bind((name).clone())) });
        std___cpp2rust_ctype_table::constructor_1(field_ptr!(this, masks_));
        if !(field!(this, is_classic_).read()) {
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(
                    0,
                    LvalueRef::bind(field_ref!(this, name_).as_pointer())
                )
            );
            {
                std___cpp2rust_ctype_table::use_c_library(LvalueRef::bind(field_ptr!(this, masks_)))
            };
            {
                std_ctype_char_::__use_table(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    array_field_ptr!(field_ptr!(this, masks_), masks),
                )
            };
        }
    }
    fn do_toupper(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        if field!(this, is_classic_).read() {
            return {
                std_ctype_char_::do_toupper_17(LvalueRef::bind(field_ptr!(this, __base)), c)
            };
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(
                0,
                LvalueRef::bind(field_ref!(this, name_).as_pointer())
            )
        );
        return ({
            let mut __tmp_81 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_81)) {
                ((__tmp_81) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_81
            }
        }) as i8;
    }
    fn do_tolower(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        if field!(this, is_classic_).read() {
            return {
                std_ctype_char_::do_tolower_19(LvalueRef::bind(field_ptr!(this, __base)), c)
            };
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(
                0,
                LvalueRef::bind(field_ref!(this, name_).as_pointer())
            )
        );
        return (libcc2rs::ctype::tolower((c as u8) as i32)) as i8;
    }
}
impl Destructible for std_ctype_byname_char_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_ctype_byname_char_::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_ctype_byname_char_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(48)]
pub struct std_ctype_byname_wchar_t_ {
    #[offset(0)]
    #[byte_size(48)]
    pub __base: std_ctype_wchar_t_,
}
impl std_ctype_byname_wchar_t_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_ctype_byname_wchar_t_>(c"St12ctype_bynameIwE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_ctype_wchar_t_>(offset_of_field!(std_ctype_wchar_t_, __base))
                .derived_ptr::<std_ctype_byname_wchar_t_>(offset_of_field!(
                    std_ctype_byname_wchar_t_,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_byname_wchar_t_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_wchar_t_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_ctype_wchar_t_>(offset_of_field!(std_ctype_wchar_t_, __base))
                .derived_ptr::<std_ctype_byname_wchar_t_>(offset_of_field!(
                    std_ctype_byname_wchar_t_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_ctype_wchar_t_>(offset_of_field!(std_ctype_wchar_t_, __base))
                .derived_ptr::<std_ctype_byname_wchar_t_>(offset_of_field!(
                    std_ctype_byname_wchar_t_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_ctype_wchar_t__VTable = std_ctype_wchar_t__VTable {
        __type: TypeInfo::of::<std_ctype_byname_wchar_t_>(c"St12ctype_bynameIwE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_ctype_byname_wchar_t_>(offset_of_field!(
                std_ctype_byname_wchar_t_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_byname_wchar_t_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        do_is_16: |__this, __a0, __a1| {
            std_ctype_wchar_t_::do_is_16(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_is_17: |__this, __a0, __a1, __a2| {
            std_ctype_wchar_t_::do_is_17(LvalueRef::bind(__this.const_cast()), __a0, __a1, __a2)
        },
        do_scan_is: |__this, __a0, __a1, __a2| {
            std_ctype_wchar_t_::do_scan_is(LvalueRef::bind(__this.const_cast()), __a0, __a1, __a2)
        },
        do_scan_not: |__this, __a0, __a1, __a2| {
            std_ctype_wchar_t_::do_scan_not(LvalueRef::bind(__this.const_cast()), __a0, __a1, __a2)
        },
        do_toupper_20: |__this, __a0| {
            std_ctype_wchar_t_::do_toupper_20(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_toupper_21: |__this, __a0, __a1| {
            std_ctype_wchar_t_::do_toupper_21(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_tolower_22: |__this, __a0| {
            std_ctype_wchar_t_::do_tolower_22(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_tolower_23: |__this, __a0, __a1| {
            std_ctype_wchar_t_::do_tolower_23(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_widen_24: |__this, __a0| {
            std_ctype_wchar_t_::do_widen_24(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_widen_25: |__this, __a0, __a1, __a2| {
            std_ctype_wchar_t_::do_widen_25(LvalueRef::bind(__this.const_cast()), __a0, __a1, __a2)
        },
        do_narrow_26: |__this, __a0, __a1| {
            std_ctype_wchar_t_::do_narrow_26(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_narrow_27: |__this, __a0, __a1, __a2, __a3| {
            std_ctype_wchar_t_::do_narrow_27(
                LvalueRef::bind(__this.const_cast()),
                __a0,
                __a1,
                __a2,
                __a3,
            )
        },
    };
}
impl std_ctype_byname_wchar_t_ {
    fn delete_virtual(__p: Ptr<std_ctype_byname_wchar_t_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_ctype_byname_wchar_t_ {
    fn destroy_virtual(this: LvalueRef<std_ctype_byname_wchar_t_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_ctype_byname_wchar_t_ {
    pub fn constructor_2(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>, mut references: usize) {
        let name = name.const_cast();
        std_ctype_wchar_t_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind((name).clone()),
            references,
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_ctype_byname_wchar_t_::__VTABLE_0));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_ctype_byname_wchar_t_::__VTABLE_1));
    }
}
impl Destructible for std_ctype_byname_wchar_t_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_ctype_byname_wchar_t_::__VTABLE_0));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_ctype_byname_wchar_t_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
thread_local!(
    static table_191: Value<std___cpp2rust_ctype_table> = Rc::new(RefCell::new({
        let __v: Value<std___cpp2rust_ctype_table> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_ctype_table::constructor_1(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
thread_local!(
    static all_192: Value<Box<[u16]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        256 as u16,
        512 as u16,
        1024 as u16,
        2048 as u16,
        4096 as u16,
        8192 as u16,
        16384 as u16,
        2 as u16,
        4 as u16,
        1 as u16,
    ])));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(88)]
pub struct std_basic_ios_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_ios_base,
    #[offset(64)]
    #[byte_size(8)]
    buffer_: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    #[offset(72)]
    #[byte_size(8)]
    tie_: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    #[offset(80)]
    fill_: i8,
    #[offset(81)]
    has_fill_: bool,
}
impl std_basic_ios_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ios_char__std_char_traits_char__>(
            c"St9basic_iosIcSt11char_traitsIcEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ios_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_ios_char__std_char_traits_char__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ios_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_ios_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ios_char__std_char_traits_char__ {
    pub fn clear(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        let __rhs = if !((field!(this, buffer_).cloned()).is_null()) {
            state
        } else {
            { operator_bitor_74(state, 1 as std__Ios_Iostate) }
        };
        field!(field!(this, __base), state_).write(__rhs);
        if (({
            operator_bitand_135(
                field!(field!(this, __base), exceptions_).read(),
                field!(field!(this, __base), state_).read(),
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            {
                temporary!(__tmp_82: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ::libcc2rs::throw(
                    {
                        let __p =
                            Ptr::alloc(<std_ios_base_failure as ZeroInitialization>::zero_init());
                        std_ios_base_failure::constructor_2(
                            __p.clone(),
                            Ptr::<i8>::from_string_literal(b"basic_ios::clear"),
                            LvalueRef::bind(temporary!(
                                __tmp_82 = Rc::new(RefCell::new({
                                    make_error_code_123(std_io_errc_stream)
                                }))
                            )),
                        );
                        __p
                    },
                    "failure",
                    [
                        ("NSt8ios_base7failureE", |__p| Box::new(__p)),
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
    pub fn setstate(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        {
            std_basic_ios_char__std_char_traits_char__::clear(LvalueRef::bind(this.clone()), {
                operator_bitor_74(field!(field!(this, __base), state_).read(), state)
            })
        };
    }
    pub fn good(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == ((0 as std__Ios_Iostate) as i32);
    }
    pub fn bad(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({
            operator_bitand_135(
                field!(field!(this, __base), state_).read(),
                1 as std__Ios_Iostate,
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32);
    }
    pub fn tie_14(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.const_cast();
        return field!(this, tie_).cloned();
    }
    pub fn tie_15(
        this: LvalueRef<Self>,
        mut stream: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    ) -> Ptr<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let mut old: Ptr<std_basic_ostream_char__std_char_traits_char__> =
            field!(this, tie_).cloned();
        field!(this, tie_).write((stream).clone());
        return old;
    }
    pub fn rdbuf_16(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.const_cast();
        return field!(this, buffer_).cloned();
    }
    pub fn fill_19(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return if field!(this, has_fill_).read() {
            field!(this, fill_).read()
        } else {
            {
                std_basic_ios_char__std_char_traits_char__::widen(
                    LvalueRef::bind(this.clone()),
                    ' ' as i8,
                )
            }
        };
    }
    pub fn widen(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return {
            std_ctype_char_::widen_10(
                LvalueRef::bind(
                    ({
                        use_facet_70(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            locale_
                        )))
                    })
                    .const_cast(),
                ),
                c,
            )
        };
    }
    pub fn __set_bad(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        operator_bitor_assign_136(
            LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
            1 as std__Ios_Iostate,
        );
        if (({
            operator_bitand_135(
                field!(field!(this, __base), exceptions_).read(),
                1 as std__Ios_Iostate,
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            ::libcc2rs::rethrow();
        }
    }
    pub fn __set_state(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        operator_bitor_assign_136(
            LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
            state,
        );
    }
    fn constructor_2(this: Ptr<Self>) {
        std_ios_base::constructor_2(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_ios_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, buffer_)
            .write(Ptr::<std_basic_streambuf_char__std_char_traits_char__>::null());
        field!(this, tie_).write(Ptr::<std_basic_ostream_char__std_char_traits_char__>::null());
        field!(this, fill_).write(0_i8);
        field!(this, has_fill_).write(false);
    }
    fn init(
        this: LvalueRef<Self>,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        let this = this.as_pointer();
        let __rhs = { operator_bitor_129(4096 as std__Ios_Fmtflags, 2 as std__Ios_Fmtflags) };
        field!(field!(this, __base), flags_).write(__rhs);
        field!(field!(this, __base), precision_).write(6_isize);
        field!(field!(this, __base), width_).write(0_isize);
        field!(field!(this, __base), exceptions_).write(0 as std__Ios_Iostate);
        field!(this, tie_).write(Ptr::<std_basic_ostream_char__std_char_traits_char__>::null());
        field!(this, has_fill_).write(false);
        field!(this, buffer_).write((buffer).clone());
        field!(field!(this, __base), state_).write(if !((buffer).is_null()) {
            goodbit_158.with(|rc| *rc.borrow())
        } else {
            badbit_157.with(|rc| *rc.borrow())
        });
    }
    fn swap(this: LvalueRef<Self>, other: LvalueRef<std_basic_ios_char__std_char_traits_char__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_ios_base::__swap_format(
                LvalueRef::bind(field_ptr!(this, __base)),
                LvalueRef::bind(field_ptr!(other, __base)),
            )
        };
        swap(
            (field_ptr!(this, tie_)).bind_lvalue(),
            (field_ptr!(other, tie_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, fill_)).bind_lvalue(),
            (field_ptr!(other, fill_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, has_fill_)).bind_lvalue(),
            (field_ptr!(other, has_fill_)).bind_lvalue(),
        );
    }
}
impl Destructible for std_basic_ios_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_ios_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(88)]
pub struct std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_ios_base,
    #[offset(64)]
    #[byte_size(8)]
    buffer_: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    #[offset(72)]
    #[byte_size(8)]
    tie_: Ptr<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    #[offset(80)]
    fill_: i32,
    #[offset(84)]
    has_fill_: bool,
}
impl std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
            c"St9basic_iosIwSt11char_traitsIwEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    fn delete_virtual(__p: Ptr<std_basic_ios_wchar_t__std_char_traits_wchar_t__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    fn destroy_virtual(this: LvalueRef<std_basic_ios_wchar_t__std_char_traits_wchar_t__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    pub fn clear(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        let __rhs = if !((field!(this, buffer_).cloned()).is_null()) {
            state
        } else {
            { operator_bitor_74(state, 1 as std__Ios_Iostate) }
        };
        field!(field!(this, __base), state_).write(__rhs);
        if (({
            operator_bitand_135(
                field!(field!(this, __base), exceptions_).read(),
                field!(field!(this, __base), state_).read(),
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            {
                temporary!(__tmp_83: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ::libcc2rs::throw(
                    {
                        let __p =
                            Ptr::alloc(<std_ios_base_failure as ZeroInitialization>::zero_init());
                        std_ios_base_failure::constructor_2(
                            __p.clone(),
                            Ptr::<i8>::from_string_literal(b"basic_ios::clear"),
                            LvalueRef::bind(temporary!(
                                __tmp_83 = Rc::new(RefCell::new({
                                    make_error_code_123(std_io_errc_stream)
                                }))
                            )),
                        );
                        __p
                    },
                    "failure",
                    [
                        ("NSt8ios_base7failureE", |__p| Box::new(__p)),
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
    pub fn setstate(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::clear(
                LvalueRef::bind(this.clone()),
                { operator_bitor_74(field!(field!(this, __base), state_).read(), state) },
            )
        };
    }
    pub fn good(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == ((0 as std__Ios_Iostate) as i32);
    }
    pub fn bad(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({
            operator_bitand_135(
                field!(field!(this, __base), state_).read(),
                1 as std__Ios_Iostate,
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32);
    }
    pub fn tie_14(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.const_cast();
        return field!(this, tie_).cloned();
    }
    pub fn tie_15(
        this: LvalueRef<Self>,
        mut stream: Ptr<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    ) -> Ptr<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_pointer();
        let mut old: Ptr<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> =
            field!(this, tie_).cloned();
        field!(this, tie_).write((stream).clone());
        return old;
    }
    pub fn rdbuf_16(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__> {
        let this = this.const_cast();
        return field!(this, buffer_).cloned();
    }
    pub fn fill_19(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return if field!(this, has_fill_).read() {
            field!(this, fill_).read()
        } else {
            {
                std_basic_ios_wchar_t__std_char_traits_wchar_t__::widen(
                    LvalueRef::bind(this.clone()),
                    ' ' as i8,
                )
            }
        };
    }
    pub fn widen(this: LvalueRef<Const<Self>>, mut c: i8) -> i32 {
        let this = this.const_cast();
        return {
            std_ctype_wchar_t_::widen_10(
                LvalueRef::bind(
                    ({
                        use_facet_121(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            locale_
                        )))
                    })
                    .const_cast(),
                ),
                c,
            )
        };
    }
    pub fn __set_bad(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        operator_bitor_assign_136(
            LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
            1 as std__Ios_Iostate,
        );
        if (({
            operator_bitand_135(
                field!(field!(this, __base), exceptions_).read(),
                1 as std__Ios_Iostate,
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            ::libcc2rs::rethrow();
        }
    }
    pub fn __set_state(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        operator_bitor_assign_136(
            LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
            state,
        );
    }
    fn constructor_2(this: Ptr<Self>) {
        std_ios_base::constructor_2(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_ios_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        field!(this, buffer_)
            .write(Ptr::<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>::null());
        field!(this, tie_)
            .write(Ptr::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>::null());
        field!(this, fill_).write(0_i32);
        field!(this, has_fill_).write(false);
    }
    fn init(
        this: LvalueRef<Self>,
        mut buffer: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let this = this.as_pointer();
        let __rhs = { operator_bitor_129(4096 as std__Ios_Fmtflags, 2 as std__Ios_Fmtflags) };
        field!(field!(this, __base), flags_).write(__rhs);
        field!(field!(this, __base), precision_).write(6_isize);
        field!(field!(this, __base), width_).write(0_isize);
        field!(field!(this, __base), exceptions_).write(0 as std__Ios_Iostate);
        field!(this, tie_)
            .write(Ptr::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>::null());
        field!(this, has_fill_).write(false);
        field!(this, buffer_).write((buffer).clone());
        field!(field!(this, __base), state_).write(if !((buffer).is_null()) {
            goodbit_158.with(|rc| *rc.borrow())
        } else {
            badbit_157.with(|rc| *rc.borrow())
        });
    }
    fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_ios_base::__swap_format(
                LvalueRef::bind(field_ptr!(this, __base)),
                LvalueRef::bind(field_ptr!(other, __base)),
            )
        };
        swap(
            (field_ptr!(this, tie_)).bind_lvalue(),
            (field_ptr!(other, tie_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, fill_)).bind_lvalue(),
            (field_ptr!(other, fill_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, has_fill_)).bind_lvalue(),
            (field_ptr!(other, has_fill_)).bind_lvalue(),
        );
    }
}
impl Destructible for std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_ios_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(88)]
pub struct std_basic_ios_char__Tr_ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_ios_base,
    #[offset(64)]
    #[byte_size(8)]
    buffer_: Ptr<std_basic_streambuf_char__Tr_>,
    #[offset(72)]
    #[byte_size(8)]
    tie_: Ptr<std_basic_ostream_char__Tr_>,
    #[offset(80)]
    fill_: i8,
    #[offset(81)]
    has_fill_: bool,
}
impl std_basic_ios_char__Tr_ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ios_char__Tr_>(c"St9basic_iosIc2TrE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_basic_ios_char__Tr_>(offset_of_field!(
                std_basic_ios_char__Tr_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__Tr_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_basic_ios_char__Tr_>(offset_of_field!(
                std_basic_ios_char__Tr_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_basic_ios_char__Tr_>(offset_of_field!(
                std_basic_ios_char__Tr_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ios_char__Tr_ {
    fn delete_virtual(__p: Ptr<std_basic_ios_char__Tr_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ios_char__Tr_ {
    fn destroy_virtual(this: LvalueRef<std_basic_ios_char__Tr_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ios_char__Tr_ {
    pub fn clear(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        let __rhs = if !((field!(this, buffer_).cloned()).is_null()) {
            state
        } else {
            { operator_bitor_74(state, 1 as std__Ios_Iostate) }
        };
        field!(field!(this, __base), state_).write(__rhs);
        if (({
            operator_bitand_135(
                field!(field!(this, __base), exceptions_).read(),
                field!(field!(this, __base), state_).read(),
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            {
                temporary!(__tmp_84: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ::libcc2rs::throw(
                    {
                        let __p =
                            Ptr::alloc(<std_ios_base_failure as ZeroInitialization>::zero_init());
                        std_ios_base_failure::constructor_2(
                            __p.clone(),
                            Ptr::<i8>::from_string_literal(b"basic_ios::clear"),
                            LvalueRef::bind(temporary!(
                                __tmp_84 = Rc::new(RefCell::new({
                                    make_error_code_123(std_io_errc_stream)
                                }))
                            )),
                        );
                        __p
                    },
                    "failure",
                    [
                        ("NSt8ios_base7failureE", |__p| Box::new(__p)),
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
    pub fn setstate(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        {
            std_basic_ios_char__Tr_::clear(LvalueRef::bind(this.clone()), {
                operator_bitor_74(field!(field!(this, __base), state_).read(), state)
            })
        };
    }
    pub fn good(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == ((0 as std__Ios_Iostate) as i32);
    }
    pub fn bad(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({
            operator_bitand_135(
                field!(field!(this, __base), state_).read(),
                1 as std__Ios_Iostate,
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32);
    }
    pub fn tie_14(this: LvalueRef<Const<Self>>) -> Ptr<std_basic_ostream_char__Tr_> {
        let this = this.const_cast();
        return field!(this, tie_).cloned();
    }
    pub fn rdbuf_16(this: LvalueRef<Const<Self>>) -> Ptr<std_basic_streambuf_char__Tr_> {
        let this = this.const_cast();
        return field!(this, buffer_).cloned();
    }
    pub fn fill_19(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return if field!(this, has_fill_).read() {
            field!(this, fill_).read()
        } else {
            { std_basic_ios_char__Tr_::widen(LvalueRef::bind(this.clone()), ' ' as i8) }
        };
    }
    pub fn widen(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return {
            std_ctype_char_::widen_10(
                LvalueRef::bind(
                    ({
                        use_facet_70(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            locale_
                        )))
                    })
                    .const_cast(),
                ),
                c,
            )
        };
    }
    pub fn __set_bad(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        operator_bitor_assign_136(
            LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
            1 as std__Ios_Iostate,
        );
        if (({
            operator_bitand_135(
                field!(field!(this, __base), exceptions_).read(),
                1 as std__Ios_Iostate,
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            ::libcc2rs::rethrow();
        }
    }
    pub fn __set_state(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        operator_bitor_assign_136(
            LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
            state,
        );
    }
    fn constructor_2(this: Ptr<Self>) {
        std_ios_base::constructor_2(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_basic_ios_char__Tr_::__VTABLE_0));
        field!(this, buffer_).write(Ptr::<std_basic_streambuf_char__Tr_>::null());
        field!(this, tie_).write(Ptr::<std_basic_ostream_char__Tr_>::null());
        field!(this, fill_).write(0_i8);
        field!(this, has_fill_).write(false);
    }
    fn init(this: LvalueRef<Self>, mut buffer: Ptr<std_basic_streambuf_char__Tr_>) {
        let this = this.as_pointer();
        let __rhs = { operator_bitor_129(4096 as std__Ios_Fmtflags, 2 as std__Ios_Fmtflags) };
        field!(field!(this, __base), flags_).write(__rhs);
        field!(field!(this, __base), precision_).write(6_isize);
        field!(field!(this, __base), width_).write(0_isize);
        field!(field!(this, __base), exceptions_).write(0 as std__Ios_Iostate);
        field!(this, tie_).write(Ptr::<std_basic_ostream_char__Tr_>::null());
        field!(this, has_fill_).write(false);
        field!(this, buffer_).write((buffer).clone());
        field!(field!(this, __base), state_).write(if !((buffer).is_null()) {
            goodbit_158.with(|rc| *rc.borrow())
        } else {
            badbit_157.with(|rc| *rc.borrow())
        });
    }
}
impl Destructible for std_basic_ios_char__Tr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_basic_ios_char__Tr_::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_basic_ostream_char__sentry {
    #[offset(0)]
    #[byte_size(8)]
    stream_: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    #[offset(8)]
    ok_: bool,
}
impl std_basic_ostream_char__sentry {
    pub fn constructor_1(
        this: Ptr<Self>,
        stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let stream = stream.as_pointer();
        field!(this, stream_).write((stream).clone());
        field!(this, ok_).write(false);
        if (!(({
            std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        })
        .is_null()))
            && ({
                std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                    field!(stream, __vbase_ptr).cloned(),
                ))
            })
        {
            {
                std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind({
                    std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                        field!(stream, __vbase_ptr).cloned(),
                    ))
                }))
            };
        }
        if {
            std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        } {
            field!(this, ok_).write(true);
        } else if {
            std_basic_ios_char__std_char_traits_char__::bad(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        } {
            {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(field!(stream, __vbase_ptr).cloned()),
                    4 as std__Ios_Iostate,
                )
            };
        }
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, ok_).read();
    }
}
impl Destructible for std_basic_ostream_char__sentry {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ((({
            operator_bitand_128(
                {
                    std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                        field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                        __base
                    )))
                },
                8192 as std__Ios_Fmtflags,
            )
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32))
            && (!(libcc2rs::uncaught_exceptions() > 0))
            && ({
                std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                    field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                ))
            })
            && (!(({
                std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                ))
            })
            .is_null()))
            && (({
                std_basic_streambuf_char__std_char_traits_char__::pubsync(LvalueRef::bind({
                    std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                        field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                    ))
                }))
            }) == -1_i32)
        {
            {
                std_basic_ios_char__std_char_traits_char__::__set_state(
                    LvalueRef::bind(field!(field!(this, stream_).cloned(), __vbase_ptr).cloned()),
                    1 as std__Ios_Iostate,
                )
            };
        }
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(96)]
pub struct std_basic_ostream_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
}
impl std_basic_ostream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ostream_char__std_char_traits_char__>(c"So"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ostream_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_ostream_char__std_char_traits_char__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ostream_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_ostream_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostream_char__std_char_traits_char__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub fn constructor_1_base(
        this: Ptr<Self>,
        __complete: bool,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                (buffer).clone(),
            )
        };
    }
    pub fn put(
        this: LvalueRef<Self>,
        mut c: i8,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((this).clone()))
        );
        if { std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || {
                if {
                    temporary!(__tmp_85: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_86: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_85 = Rc::new(RefCell::new({
                                std_basic_streambuf_char__std_char_traits_char__::sputc(
                                    LvalueRef::bind({
                                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                            LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                                        )
                                    }),
                                    c,
                                )
                            }))
                        );
                        temporary!(
                            __tmp_86 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32))
                        );
                        char_traits_eq_int_type_72(
                            LvalueRef::bind(__tmp_85.as_pointer()),
                            LvalueRef::bind(__tmp_86.as_pointer()),
                        )
                    }
                } {
                    state = 1 as std__Ios_Iostate;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        state,
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn flush(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        if !(({
            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                field!(this, __vbase_ptr).cloned(),
            ))
        })
        .is_null())
        {
            object!(
                ok,
                std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((this).clone()))
            );
            if { std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
                let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
                match ::libcc2rs::catch::<()>(&["..."], || {
                    if ({
                        std_basic_streambuf_char__std_char_traits_char__::pubsync(LvalueRef::bind(
                            {
                                std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                    LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                                )
                            },
                        ))
                    }) == -1_i32
                    {
                        state = 1 as std__Ios_Iostate;
                    };
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        {
                            std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                                field!(this, __vbase_ptr).cloned(),
                            ))
                        };
                    }
                    _ => unreachable!(),
                };
                if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                    {
                        std_basic_ios_char__std_char_traits_char__::setstate(
                            LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                            state,
                        )
                    };
                }
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn __put_text(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: isize,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((this).clone()))
        );
        if { std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let mut good: bool = true;
            match ::libcc2rs::catch::<()>(&["..."], || {
                let mut padding: isize = if ({
                    std_ios_base::width_11(LvalueRef::bind(field_ptr!(
                        field!(this, __vbase_ptr).cloned(),
                        __base
                    )))
                }) > n
                {
                    ({
                        std_ios_base::width_11(LvalueRef::bind(field_ptr!(
                            field!(this, __vbase_ptr).cloned(),
                            __base
                        )))
                    }) - n
                } else {
                    0_isize
                };
                let mut left: bool = (({
                    operator_bitand_128(
                        {
                            std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                                field!(this, __vbase_ptr).cloned(),
                                __base
                            )))
                        },
                        176 as std__Ios_Fmtflags,
                    )
                }) as i32)
                    == ((32 as std__Ios_Fmtflags) as i32);
                good = ((left)
                    || ({
                        std_basic_ostream_char__std_char_traits_char__::__pad(
                            LvalueRef::bind(this.clone()),
                            padding,
                        )
                    }))
                    && ({
                        {
                            std_basic_streambuf_char__std_char_traits_char__::sputn(
                                LvalueRef::bind({
                                    std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                                    )
                                }),
                                (chars).clone(),
                                n,
                            )
                        }
                    } == { n })
                    && ((!(left))
                        || ({
                            std_basic_ostream_char__std_char_traits_char__::__pad(
                                LvalueRef::bind(this.clone()),
                                padding,
                            )
                        }));
                {
                    std_ios_base::width_12(
                        LvalueRef::bind(field_ptr!(field!(this, __vbase_ptr).cloned(), __base)),
                        0_isize,
                    )
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if !(good) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        1 as std__Ios_Iostate,
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_ios_char__std_char_traits_char__::swap(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                LvalueRef::bind(field!(other, __vbase_ptr).cloned()),
            )
        };
    }
    fn __pad(this: LvalueRef<Self>, mut n: isize) -> bool {
        let this = this.as_pointer();
        let mut fill: i8 = {
            std_basic_ios_char__std_char_traits_char__::fill_19(LvalueRef::bind(
                field!(this, __vbase_ptr).cloned(),
            ))
        };
        'loop_: while n > 0_isize {
            'for_body: {
                if {
                    temporary!(__tmp_87: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_88: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_87 = Rc::new(RefCell::new({
                                std_basic_streambuf_char__std_char_traits_char__::sputc(
                                    LvalueRef::bind({
                                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                            LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                                        )
                                    }),
                                    fill,
                                )
                            }))
                        );
                        temporary!(
                            __tmp_88 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32))
                        );
                        char_traits_eq_int_type_72(
                            LvalueRef::bind(__tmp_87.as_pointer()),
                            LvalueRef::bind(__tmp_88.as_pointer()),
                        )
                    }
                } {
                    return false;
                }
            }
            n.prefix_dec();
        }
        return true;
    }
}
impl Destructible for std_basic_ostream_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_ostream_char__std_char_traits_char__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_ostream_char__std_char_traits_char__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_basic_ostream_wchar_t__sentry {
    #[offset(0)]
    #[byte_size(8)]
    stream_: Ptr<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    #[offset(8)]
    ok_: bool,
}
impl std_basic_ostream_wchar_t__sentry {
    pub fn constructor_1(
        this: Ptr<Self>,
        stream: LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let stream = stream.as_pointer();
        field!(this, stream_).write((stream).clone());
        field!(this, ok_).write(false);
        if (!(({
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::tie_14(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        })
        .is_null()))
            && ({
                std_basic_ios_wchar_t__std_char_traits_wchar_t__::good(LvalueRef::bind(
                    field!(stream, __vbase_ptr).cloned(),
                ))
            })
        {
            {
                std_basic_ostream_wchar_t__std_char_traits_wchar_t__::flush(LvalueRef::bind({
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__::tie_14(LvalueRef::bind(
                        field!(stream, __vbase_ptr).cloned(),
                    ))
                }))
            };
        }
        if {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::good(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        } {
            field!(this, ok_).write(true);
        } else if {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::bad(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        } {
            {
                std_basic_ios_wchar_t__std_char_traits_wchar_t__::setstate(
                    LvalueRef::bind(field!(stream, __vbase_ptr).cloned()),
                    4 as std__Ios_Iostate,
                )
            };
        }
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, ok_).read();
    }
}
impl Destructible for std_basic_ostream_wchar_t__sentry {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ((({
            operator_bitand_128(
                {
                    std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                        field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                        __base
                    )))
                },
                8192 as std__Ios_Fmtflags,
            )
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32))
            && (!(libcc2rs::uncaught_exceptions() > 0))
            && ({
                std_basic_ios_wchar_t__std_char_traits_wchar_t__::good(LvalueRef::bind(
                    field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                ))
            })
            && (!(({
                std_basic_ios_wchar_t__std_char_traits_wchar_t__::rdbuf_16(LvalueRef::bind(
                    field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                ))
            })
            .is_null()))
            && (({
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pubsync(LvalueRef::bind({
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__::rdbuf_16(LvalueRef::bind(
                        field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                    ))
                }))
            }) == -1_i32)
        {
            {
                std_basic_ios_wchar_t__std_char_traits_wchar_t__::__set_state(
                    LvalueRef::bind(field!(field!(this, stream_).cloned(), __vbase_ptr).cloned()),
                    1 as std__Ios_Iostate,
                )
            };
        }
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(96)]
pub struct std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
}
impl std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>(
            c"St13basic_ostreamIwSt11char_traitsIwEE",
        ),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    fn delete_virtual(__p: Ptr<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    fn destroy_virtual(this: LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut buffer: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub fn constructor_1_base(
        this: Ptr<Self>,
        __complete: bool,
        mut buffer: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                (buffer).clone(),
            )
        };
    }
    pub fn flush(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_pointer();
        if !(({
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::rdbuf_16(LvalueRef::bind(
                field!(this, __vbase_ptr).cloned(),
            ))
        })
        .is_null())
        {
            object!(
                ok,
                std_basic_ostream_wchar_t__sentry::constructor_1(LvalueRef::bind((this).clone()))
            );
            if { std_basic_ostream_wchar_t__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
                let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
                match ::libcc2rs::catch::<()>(&["..."], || {
                    if ({
                        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pubsync(
                            LvalueRef::bind({
                                std_basic_ios_wchar_t__std_char_traits_wchar_t__::rdbuf_16(
                                    LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                                )
                            }),
                        )
                    }) == -1_i32
                    {
                        state = 1 as std__Ios_Iostate;
                    };
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        {
                            std_basic_ios_wchar_t__std_char_traits_wchar_t__::__set_bad(
                                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                            )
                        };
                    }
                    _ => unreachable!(),
                };
                if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                    {
                        std_basic_ios_wchar_t__std_char_traits_wchar_t__::setstate(
                            LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                            state,
                        )
                    };
                }
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn __put_text(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: isize,
    ) -> LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_pointer();
        object!(
            ok,
            std_basic_ostream_wchar_t__sentry::constructor_1(LvalueRef::bind((this).clone()))
        );
        if { std_basic_ostream_wchar_t__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let mut good: bool = true;
            match ::libcc2rs::catch::<()>(&["..."], || {
                let mut padding: isize = if ({
                    std_ios_base::width_11(LvalueRef::bind(field_ptr!(
                        field!(this, __vbase_ptr).cloned(),
                        __base
                    )))
                }) > n
                {
                    ({
                        std_ios_base::width_11(LvalueRef::bind(field_ptr!(
                            field!(this, __vbase_ptr).cloned(),
                            __base
                        )))
                    }) - n
                } else {
                    0_isize
                };
                let mut left: bool = (({
                    operator_bitand_128(
                        {
                            std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                                field!(this, __vbase_ptr).cloned(),
                                __base
                            )))
                        },
                        176 as std__Ios_Fmtflags,
                    )
                }) as i32)
                    == ((32 as std__Ios_Fmtflags) as i32);
                good = ((left)
                    || ({
                        std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__pad(
                            LvalueRef::bind(this.clone()),
                            padding,
                        )
                    }))
                    && ({
                        {
                            std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sputn(
                                LvalueRef::bind({
                                    std_basic_ios_wchar_t__std_char_traits_wchar_t__::rdbuf_16(
                                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                                    )
                                }),
                                (chars).clone(),
                                n,
                            )
                        }
                    } == { n })
                    && ((!(left))
                        || ({
                            std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__pad(
                                LvalueRef::bind(this.clone()),
                                padding,
                            )
                        }));
                {
                    std_ios_base::width_12(
                        LvalueRef::bind(field_ptr!(field!(this, __vbase_ptr).cloned(), __base)),
                        0_isize,
                    )
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_wchar_t__std_char_traits_wchar_t__::__set_bad(
                            LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        )
                    };
                }
                _ => unreachable!(),
            };
            if !(good) {
                {
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        1 as std__Ios_Iostate,
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::swap(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                LvalueRef::bind(field!(other, __vbase_ptr).cloned()),
            )
        };
    }
    fn __pad(this: LvalueRef<Self>, mut n: isize) -> bool {
        let this = this.as_pointer();
        let mut fill: i32 = {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::fill_19(LvalueRef::bind(
                field!(this, __vbase_ptr).cloned(),
            ))
        };
        'loop_: while n > 0_isize {
            'for_body: {
                if {
                    temporary!(__tmp_89: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_90: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_89 = Rc::new(RefCell::new({
                                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sputc(
                                    LvalueRef::bind({
                                        std_basic_ios_wchar_t__std_char_traits_wchar_t__::rdbuf_16(
                                            LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                                        )
                                    }),
                                    fill,
                                )
                            }))
                        );
                        temporary!(
                            __tmp_90 = Rc::new(RefCell::new(({ char_traits_eof_175() }) as u32))
                        );
                        char_traits_eq_int_type_176(
                            LvalueRef::bind(__tmp_89.as_pointer()),
                            LvalueRef::bind(__tmp_90.as_pointer()),
                        )
                    }
                } {
                    return false;
                }
            }
            n.prefix_dec();
        }
        return true;
    }
}
impl Destructible for std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    ) -> LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_ostream_wchar_t__std_char_traits_wchar_t__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_basic_ostream_char__Tr__sentry {
    #[offset(0)]
    #[byte_size(8)]
    stream_: Ptr<std_basic_ostream_char__Tr_>,
    #[offset(8)]
    ok_: bool,
}
impl std_basic_ostream_char__Tr__sentry {
    pub fn constructor_1(this: Ptr<Self>, stream: LvalueRef<std_basic_ostream_char__Tr_>) {
        let stream = stream.as_pointer();
        field!(this, stream_).write((stream).clone());
        field!(this, ok_).write(false);
        if (!(({
            std_basic_ios_char__Tr_::tie_14(LvalueRef::bind(field!(stream, __vbase_ptr).cloned()))
        })
        .is_null()))
            && ({
                std_basic_ios_char__Tr_::good(LvalueRef::bind(field!(stream, __vbase_ptr).cloned()))
            })
        {
            {
                std_basic_ostream_char__Tr_::flush(LvalueRef::bind({
                    std_basic_ios_char__Tr_::tie_14(LvalueRef::bind(
                        field!(stream, __vbase_ptr).cloned(),
                    ))
                }))
            };
        }
        if { std_basic_ios_char__Tr_::good(LvalueRef::bind(field!(stream, __vbase_ptr).cloned())) }
        {
            field!(this, ok_).write(true);
        } else if {
            std_basic_ios_char__Tr_::bad(LvalueRef::bind(field!(stream, __vbase_ptr).cloned()))
        } {
            {
                std_basic_ios_char__Tr_::setstate(
                    LvalueRef::bind(field!(stream, __vbase_ptr).cloned()),
                    4 as std__Ios_Iostate,
                )
            };
        }
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, ok_).read();
    }
}
impl Destructible for std_basic_ostream_char__Tr__sentry {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ((({
            operator_bitand_128(
                {
                    std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                        field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                        __base
                    )))
                },
                8192 as std__Ios_Fmtflags,
            )
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32))
            && (!(libcc2rs::uncaught_exceptions() > 0))
            && ({
                std_basic_ios_char__Tr_::good(LvalueRef::bind(
                    field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                ))
            })
            && (!(({
                std_basic_ios_char__Tr_::rdbuf_16(LvalueRef::bind(
                    field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                ))
            })
            .is_null()))
            && (({
                std_basic_streambuf_char__Tr_::pubsync(LvalueRef::bind({
                    std_basic_ios_char__Tr_::rdbuf_16(LvalueRef::bind(
                        field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                    ))
                }))
            }) == -1_i32)
        {
            {
                std_basic_ios_char__Tr_::__set_state(
                    LvalueRef::bind(field!(field!(this, stream_).cloned(), __vbase_ptr).cloned()),
                    1 as std__Ios_Iostate,
                )
            };
        }
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(96)]
pub struct std_basic_ostream_char__Tr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__Tr_>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__Tr_>,
}
impl std_basic_ostream_char__Tr_ {
    const __VTABLE_0: std_ios_base_VTable =
        std_ios_base_VTable {
            __type: TypeInfo::of::<std_basic_ostream_char__Tr_>(c"St13basic_ostreamIc2TrE"),
            __cast: |__this, __type| {
                let __p = VirtualBase::<std_basic_ios_char__Tr_>::owner::<
                    std_basic_ostream_char__Tr_,
                >(&(__this).derived_ptr::<std_basic_ios_char__Tr_>(
                    offset_of_field!(std_basic_ios_char__Tr_, __base),
                ));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std_basic_ostream_char__Tr_>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std_basic_ios_char__Tr_>() {
                    return Some(Box::new(
                        (__p)
                            .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                            .clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = VirtualBase::<std_basic_ios_char__Tr_>::owner::<
                    std_basic_ostream_char__Tr_,
                >(&(__this).derived_ptr::<std_basic_ios_char__Tr_>(
                    offset_of_field!(std_basic_ios_char__Tr_, __base),
                ));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = VirtualBase::<std_basic_ios_char__Tr_>::owner::<
                    std_basic_ostream_char__Tr_,
                >(&(__this).derived_ptr::<std_basic_ios_char__Tr_>(
                    offset_of_field!(std_basic_ios_char__Tr_, __base),
                ));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
        };
}
impl std_basic_ostream_char__Tr_ {
    fn delete_virtual(__p: Ptr<std_basic_ostream_char__Tr_>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ostream_char__Tr_ {
    fn destroy_virtual(this: LvalueRef<std_basic_ostream_char__Tr_>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostream_char__Tr_ {
    pub fn flush(this: LvalueRef<Self>) -> LvalueRef<std_basic_ostream_char__Tr_> {
        let this = this.as_pointer();
        if !(({
            std_basic_ios_char__Tr_::rdbuf_16(LvalueRef::bind(field!(this, __vbase_ptr).cloned()))
        })
        .is_null())
        {
            object!(
                ok,
                std_basic_ostream_char__Tr__sentry::constructor_1(LvalueRef::bind((this).clone()))
            );
            if { std_basic_ostream_char__Tr__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
                let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
                match ::libcc2rs::catch::<()>(&["..."], || {
                    if ({
                        std_basic_streambuf_char__Tr_::pubsync(LvalueRef::bind({
                            std_basic_ios_char__Tr_::rdbuf_16(LvalueRef::bind(
                                field!(this, __vbase_ptr).cloned(),
                            ))
                        }))
                    }) == -1_i32
                    {
                        state = 1 as std__Ios_Iostate;
                    };
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        {
                            std_basic_ios_char__Tr_::__set_bad(LvalueRef::bind(
                                field!(this, __vbase_ptr).cloned(),
                            ))
                        };
                    }
                    _ => unreachable!(),
                };
                if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                    {
                        std_basic_ios_char__Tr_::setstate(
                            LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                            state,
                        )
                    };
                }
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn __put_text(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: isize,
    ) -> LvalueRef<std_basic_ostream_char__Tr_> {
        let this = this.as_pointer();
        object!(
            ok,
            std_basic_ostream_char__Tr__sentry::constructor_1(LvalueRef::bind((this).clone()))
        );
        if { std_basic_ostream_char__Tr__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let mut good: bool = true;
            match ::libcc2rs::catch::<()>(&["..."], || {
                let mut padding: isize = if ({
                    std_ios_base::width_11(LvalueRef::bind(field_ptr!(
                        field!(this, __vbase_ptr).cloned(),
                        __base
                    )))
                }) > n
                {
                    ({
                        std_ios_base::width_11(LvalueRef::bind(field_ptr!(
                            field!(this, __vbase_ptr).cloned(),
                            __base
                        )))
                    }) - n
                } else {
                    0_isize
                };
                let mut left: bool = (({
                    operator_bitand_128(
                        {
                            std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                                field!(this, __vbase_ptr).cloned(),
                                __base
                            )))
                        },
                        176 as std__Ios_Fmtflags,
                    )
                }) as i32)
                    == ((32 as std__Ios_Fmtflags) as i32);
                good = ((left)
                    || ({
                        std_basic_ostream_char__Tr_::__pad(LvalueRef::bind(this.clone()), padding)
                    }))
                    && ({
                        {
                            std_basic_streambuf_char__Tr_::sputn(
                                LvalueRef::bind({
                                    std_basic_ios_char__Tr_::rdbuf_16(LvalueRef::bind(
                                        field!(this, __vbase_ptr).cloned(),
                                    ))
                                }),
                                (chars).clone(),
                                n,
                            )
                        }
                    } == { n })
                    && ((!(left))
                        || ({
                            std_basic_ostream_char__Tr_::__pad(
                                LvalueRef::bind(this.clone()),
                                padding,
                            )
                        }));
                {
                    std_ios_base::width_12(
                        LvalueRef::bind(field_ptr!(field!(this, __vbase_ptr).cloned(), __base)),
                        0_isize,
                    )
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__Tr_::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if !(good) {
                {
                    std_basic_ios_char__Tr_::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        1 as std__Ios_Iostate,
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    fn constructor_2(this: Ptr<Self>) {
        Self::constructor_2_base(this, true)
    }
    fn constructor_2_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__Tr_::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(&std_basic_ostream_char__Tr_::__VTABLE_0));
        {
            std_basic_ios_char__Tr_::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                Ptr::<std_basic_streambuf_char__Tr_>::null(),
            )
        };
    }
    fn __pad(this: LvalueRef<Self>, mut n: isize) -> bool {
        let this = this.as_pointer();
        let mut fill: i8 = {
            std_basic_ios_char__Tr_::fill_19(LvalueRef::bind(field!(this, __vbase_ptr).cloned()))
        };
        'loop_: while n > 0_isize {
            'for_body: {
                if {
                    temporary!(__tmp_91: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_92: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_91 = Rc::new(RefCell::new({
                                std_basic_streambuf_char__Tr_::sputc(
                                    LvalueRef::bind({
                                        std_basic_ios_char__Tr_::rdbuf_16(LvalueRef::bind(
                                            field!(this, __vbase_ptr).cloned(),
                                        ))
                                    }),
                                    fill,
                                )
                            }))
                        );
                        temporary!(
                            __tmp_92 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32))
                        );
                        char_traits_eq_int_type_72(
                            LvalueRef::bind(__tmp_91.as_pointer()),
                            LvalueRef::bind(__tmp_92.as_pointer()),
                        )
                    }
                } {
                    return false;
                }
            }
            n.prefix_dec();
        }
        return true;
    }
}
impl Destructible for std_basic_ostream_char__Tr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(&std_basic_ostream_char__Tr_::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn operator_shl_54(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    text: LvalueRef<Const<Vec<i8>>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_pointer();
    let text = text.const_cast();
    return LvalueRef::bind(
        ({
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind((out).clone()),
                text.decay(),
                { ((*text.upgrade().deref()).len() - 1) as isize },
            )
        })
        .as_pointer(),
    );
}
pub fn operator_shl_193(
    out: LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    text: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> {
    let out = out.as_pointer();
    let text = text.const_cast();
    return LvalueRef ::bind ( (  { std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__put_text ( LvalueRef::bind((out ).clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((text ).clone()) , ) }   ,   ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind((text ).clone()) , ) } ) as isize   , ) }   ).as_pointer() ) ;
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std_basic_istream_char__sentry {
    #[offset(0)]
    ok_: bool,
}
impl std_basic_istream_char__sentry {
    pub fn constructor_1(
        this: Ptr<Self>,
        stream: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
        mut keep_spaces: bool,
    ) {
        let stream = stream.as_pointer();
        field!(this, ok_).write(false);
        let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
        if {
            std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        } {
            match ::libcc2rs::catch::<()>(&["..."], || {
                if !(({
                    std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                        field!(stream, __vbase_ptr).cloned(),
                    ))
                })
                .is_null())
                {
                    {
                        std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind({
                            std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                                field!(stream, __vbase_ptr).cloned(),
                            ))
                        }))
                    };
                }
                if (!(keep_spaces))
                    && ((({
                        operator_bitand_128(
                            {
                                std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                                    field!(stream, __vbase_ptr).cloned(),
                                    __base
                                )))
                            },
                            4096 as std__Ios_Fmtflags,
                        )
                    }) as i32)
                        != (((0) as std__Ios_Fmtflags) as i32))
                {
                    state = {
                        std_basic_istream_char__std_char_traits_char__::__skip_spaces(
                            LvalueRef::bind((stream).clone()),
                        )
                    };
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(stream, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
        }
        if ({
            std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        }) && ((state as i32) == ((0 as std__Ios_Iostate) as i32))
        {
            field!(this, ok_).write(true);
        } else {
            {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(field!(stream, __vbase_ptr).cloned()),
                    { operator_bitor_74(state, 4 as std__Ios_Iostate) },
                )
            };
        }
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, ok_).read();
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(104)]
pub struct std_basic_istream_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    count_: isize,
}
impl std_basic_istream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_istream_char__std_char_traits_char__>(c"Si"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_istream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_istream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_istream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_istream_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_istream_char__std_char_traits_char__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_istream_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_istream_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_istream_char__std_char_traits_char__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub fn constructor_1_base(
        this: Ptr<Self>,
        __complete: bool,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, count_).write(0_isize);
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                (buffer).clone(),
            )
        };
    }
    pub fn __is_end(c: i32) -> bool {
        let c: Value<i32> = Rc::new(RefCell::new(c));
        return {
            temporary!(__tmp_93: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_93 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32)));
                char_traits_eq_int_type_72(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_93.as_pointer()),
                )
            }
        };
    }
    pub fn __skip_spaces(this: LvalueRef<Self>) -> std__Ios_Iostate {
        let this = this.as_pointer();
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_70(LvalueRef::bind(
                ({
                    std_ios_base::_M_getloc(LvalueRef::bind(field_ptr!(
                        field!(this, __vbase_ptr).cloned(),
                        __base
                    )))
                })
                .const_cast(),
            ))
        })
        .const_cast();
        let c: Value<i32> = Rc::new(RefCell::new({
            std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind({
                std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    field!(this, __vbase_ptr).cloned(),
                ))
            }))
        }));
        'loop_: while (!({
            std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() })
        })) && ({
            std_ctype_char_::is_2(
                LvalueRef::bind((kinds).clone()),
                8192 as u16,
                ({ char_traits_to_char_type_73(LvalueRef::bind(c.as_pointer())) }) as i8,
            )
        }) {
            let __rhs = {
                std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind({
                    std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                        field!(this, __vbase_ptr).cloned(),
                    ))
                }))
            };
            (*c.borrow_mut()) = __rhs;
        }
        return if { std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() }) } {
            eofbit_75.with(|rc| *rc.borrow())
        } else {
            goodbit_158.with(|rc| *rc.borrow())
        };
    }
    fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_ios_char__std_char_traits_char__::swap(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                LvalueRef::bind(field!(other, __vbase_ptr).cloned()),
            )
        };
        swap(
            ((field_ptr!(this, count_)).reinterpret_cast::<i64>()).bind_lvalue(),
            ((field_ptr!(other, count_)).reinterpret_cast::<i64>()).bind_lvalue(),
        );
    }
    pub fn __get_word_41_class__lambda_at_istream_718_1__class__lambda_at_istream_718_1_(
        this: LvalueRef<Self>,
        mut n: isize,
        start: FnPtr<fn()>,
        put: FnPtr<fn(i8)>,
    ) -> bool {
        let this = this.as_pointer();
        let start: Value<FnPtr<fn()>> = Rc::new(RefCell::new(start));
        let put: Value<FnPtr<fn(i8)>> = Rc::new(RefCell::new(put));
        let state: Value<std__Ios_Iostate> = Rc::new(RefCell::new(0 as std__Ios_Iostate));
        let mut read: isize = 0_isize;
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind((this).clone()), false)
        );
        if { std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            match ::libcc2rs::catch::<()>(&["..."], || {
                {
                    (*start.borrow()).call()
                };
                let kinds: Ptr<std_ctype_char_> = ({
                    use_facet_70(LvalueRef::bind(
                        ({
                            std_ios_base::_M_getloc(LvalueRef::bind(field_ptr!(
                                field!(this, __vbase_ptr).cloned(),
                                __base
                            )))
                        })
                        .const_cast(),
                    ))
                })
                .const_cast();
                let c: Value<i32> = Rc::new(RefCell::new({
                    std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind({
                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    }))
                }));
                'loop_: while (read < n)
                    && (!({
                        std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() })
                    }))
                    && (!({
                        std_ctype_char_::is_2(
                            LvalueRef::bind((kinds).clone()),
                            8192 as u16,
                            ({ char_traits_to_char_type_73(LvalueRef::bind(c.as_pointer())) })
                                as i8,
                        )
                    }))
                {
                    {
                        (*put.borrow()).call(
                            ({ char_traits_to_char_type_73(LvalueRef::bind(c.as_pointer())) })
                                as i8,
                        )
                    };
                    read.prefix_inc();
                    let __rhs = {
                        std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind({
                            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                                field!(this, __vbase_ptr).cloned(),
                            ))
                        }))
                    };
                    (*c.borrow_mut()) = __rhs;
                }
                if (read < n)
                    && ({
                        std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() })
                    })
                {
                    (*state.borrow_mut()) = 2 as std__Ios_Iostate;
                }
                ({
                    std_ios_base::width_12(
                        LvalueRef::bind(field_ptr!(field!(this, __vbase_ptr).cloned(), __base)),
                        0_isize,
                    )
                });
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if read == 0_isize {
                operator_bitor_assign_136(
                    LvalueRef::bind(state.as_pointer()),
                    4 as std__Ios_Iostate,
                );
            }
            if ((*state.borrow()) as i32) != ((0 as std__Ios_Iostate) as i32) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        { *state.borrow() },
                    )
                };
            }
        }
        return if { std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            true
        } else {
            false
        };
    }
    pub fn __get_line_42_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        text: LvalueRef<Vec<i8>>,
        delimiter: i8,
    ) {
        let this = this.as_pointer();
        let text = text.as_pointer();
        let delimiter: Value<i8> = Rc::new(RefCell::new(delimiter));
        let state: Value<std__Ios_Iostate> = Rc::new(RefCell::new(0 as std__Ios_Iostate));
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind((this).clone()), true)
        );
        if { std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let mut extracted: bool = false;
            match ::libcc2rs::catch::<()>(&["..."], || {
                text.with_mut(|__b0| {
                    (*__b0).clear();
                    (*__b0).push(0)
                });
                let c: Value<i32> = Rc::new(RefCell::new({
                    std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind({
                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    }))
                }));
                'loop_: while {
                    temporary!(__tmp_94: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    (!({
                        std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() })
                    })) && (!({
                        temporary!(
                            __tmp_94 = Rc::new(RefCell::new(
                                ({ char_traits_to_char_type_73(LvalueRef::bind(c.as_pointer()),) })
                                    as i8
                            ))
                        );
                        char_traits_eq_89(
                            LvalueRef::bind(__tmp_94.as_pointer()),
                            LvalueRef::bind(delimiter.as_pointer()),
                        )
                    }))
                } {
                    {
                        let mut __tmp_95 = {
                            ({ char_traits_to_char_type_73(LvalueRef::bind(c.as_pointer())) }) as i8
                        };
                        text.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push(__tmp_95);
                            (*__b0).push(0)
                        })
                    };
                    extracted = true;
                    let __rhs = {
                        std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind({
                            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                                field!(this, __vbase_ptr).cloned(),
                            ))
                        }))
                    };
                    (*c.borrow_mut()) = __rhs;
                }
                if { std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() }) } {
                    (*state.borrow_mut()) = 2 as std__Ios_Iostate;
                } else {
                    extracted = true;
                    {
                        std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind({
                            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                                field!(this, __vbase_ptr).cloned(),
                            ))
                        }))
                    };
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if !(extracted) {
                operator_bitor_assign_136(
                    LvalueRef::bind(state.as_pointer()),
                    4 as std__Ios_Iostate,
                );
            }
            if ((*state.borrow()) as i32) != ((0 as std__Ios_Iostate) as i32) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        { *state.borrow() },
                    )
                };
            }
        }
    }
}
impl Destructible for std_basic_istream_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, count_).write(0_isize);
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_istream_char__std_char_traits_char__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_istream_char__std_char_traits_char__>,
    ) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_istream_char__std_char_traits_char__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(104)]
pub struct std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    #[offset(96)]
    count_: isize,
}
impl std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_istream_wchar_t__std_char_traits_wchar_t__>(
            c"St13basic_istreamIwSt11char_traitsIwEE",
        ),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_istream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_istream_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_istream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_istream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    fn delete_virtual(__p: Ptr<std_basic_istream_wchar_t__std_char_traits_wchar_t__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    fn destroy_virtual(this: LvalueRef<std_basic_istream_wchar_t__std_char_traits_wchar_t__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut buffer: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub fn constructor_1_base(
        this: Ptr<Self>,
        __complete: bool,
        mut buffer: Ptr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        field!(this, count_).write(0_isize);
        {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                (buffer).clone(),
            )
        };
    }
    fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_istream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::swap(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                LvalueRef::bind(field!(other, __vbase_ptr).cloned()),
            )
        };
        swap(
            ((field_ptr!(this, count_)).reinterpret_cast::<i64>()).bind_lvalue(),
            ((field_ptr!(other, count_)).reinterpret_cast::<i64>()).bind_lvalue(),
        );
    }
}
impl Destructible for std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        field!(this, count_).write(0_isize);
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_istream_wchar_t__std_char_traits_wchar_t__>,
    ) -> LvalueRef<std_basic_istream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_istream_wchar_t__std_char_traits_wchar_t__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std_basic_istream_char__Tr__sentry {
    #[offset(0)]
    ok_: bool,
}
impl std_basic_istream_char__Tr__sentry {
    pub fn constructor_1(
        this: Ptr<Self>,
        stream: LvalueRef<std_basic_istream_char__Tr_>,
        mut keep_spaces: bool,
    ) {
        let stream = stream.as_pointer();
        field!(this, ok_).write(false);
        let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
        if { std_basic_ios_char__Tr_::good(LvalueRef::bind(field!(stream, __vbase_ptr).cloned())) }
        {
            match ::libcc2rs::catch::<()>(&["..."], || {
                if !(({
                    std_basic_ios_char__Tr_::tie_14(LvalueRef::bind(
                        field!(stream, __vbase_ptr).cloned(),
                    ))
                })
                .is_null())
                {
                    {
                        std_basic_ostream_char__Tr_::flush(LvalueRef::bind({
                            std_basic_ios_char__Tr_::tie_14(LvalueRef::bind(
                                field!(stream, __vbase_ptr).cloned(),
                            ))
                        }))
                    };
                }
                if (!(keep_spaces))
                    && ((({
                        operator_bitand_128(
                            {
                                std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                                    field!(stream, __vbase_ptr).cloned(),
                                    __base
                                )))
                            },
                            4096 as std__Ios_Fmtflags,
                        )
                    }) as i32)
                        != (((0) as std__Ios_Fmtflags) as i32))
                {
                    state = {
                        std_basic_istream_char__Tr_::__skip_spaces(LvalueRef::bind(
                            (stream).clone(),
                        ))
                    };
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__Tr_::__set_bad(LvalueRef::bind(
                            field!(stream, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
        }
        if ({
            std_basic_ios_char__Tr_::good(LvalueRef::bind(field!(stream, __vbase_ptr).cloned()))
        }) && ((state as i32) == ((0 as std__Ios_Iostate) as i32))
        {
            field!(this, ok_).write(true);
        } else {
            {
                std_basic_ios_char__Tr_::setstate(
                    LvalueRef::bind(field!(stream, __vbase_ptr).cloned()),
                    { operator_bitor_74(state, 4 as std__Ios_Iostate) },
                )
            };
        }
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, ok_).read();
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(104)]
pub struct std_basic_istream_char__Tr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__Tr_>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__Tr_>,
    #[offset(96)]
    count_: isize,
}
impl std_basic_istream_char__Tr_ {
    const __VTABLE_0: std_ios_base_VTable =
        std_ios_base_VTable {
            __type: TypeInfo::of::<std_basic_istream_char__Tr_>(c"St13basic_istreamIc2TrE"),
            __cast: |__this, __type| {
                let __p = VirtualBase::<std_basic_ios_char__Tr_>::owner::<
                    std_basic_istream_char__Tr_,
                >(&(__this).derived_ptr::<std_basic_ios_char__Tr_>(
                    offset_of_field!(std_basic_ios_char__Tr_, __base),
                ));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std_basic_istream_char__Tr_>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std_basic_ios_char__Tr_>() {
                    return Some(Box::new(
                        (__p)
                            .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                            .clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = VirtualBase::<std_basic_ios_char__Tr_>::owner::<
                    std_basic_istream_char__Tr_,
                >(&(__this).derived_ptr::<std_basic_ios_char__Tr_>(
                    offset_of_field!(std_basic_ios_char__Tr_, __base),
                ));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = VirtualBase::<std_basic_ios_char__Tr_>::owner::<
                    std_basic_istream_char__Tr_,
                >(&(__this).derived_ptr::<std_basic_ios_char__Tr_>(
                    offset_of_field!(std_basic_ios_char__Tr_, __base),
                ));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
        };
}
impl std_basic_istream_char__Tr_ {
    fn delete_virtual(__p: Ptr<std_basic_istream_char__Tr_>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_istream_char__Tr_ {
    fn destroy_virtual(this: LvalueRef<std_basic_istream_char__Tr_>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_istream_char__Tr_ {
    pub fn __is_end(c: i32) -> bool {
        let c: Value<i32> = Rc::new(RefCell::new(c));
        return {
            temporary!(__tmp_96: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_96 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32)));
                char_traits_eq_int_type_72(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_96.as_pointer()),
                )
            }
        };
    }
    pub fn __skip_spaces(this: LvalueRef<Self>) -> std__Ios_Iostate {
        let this = this.as_pointer();
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_70(LvalueRef::bind(
                ({
                    std_ios_base::_M_getloc(LvalueRef::bind(field_ptr!(
                        field!(this, __vbase_ptr).cloned(),
                        __base
                    )))
                })
                .const_cast(),
            ))
        })
        .const_cast();
        let c: Value<i32> = Rc::new(RefCell::new({
            std_basic_streambuf_char__Tr_::sgetc(LvalueRef::bind({
                std_basic_ios_char__Tr_::rdbuf_16(LvalueRef::bind(
                    field!(this, __vbase_ptr).cloned(),
                ))
            }))
        }));
        'loop_: while (!({ std_basic_istream_char__Tr_::__is_end({ *c.borrow() }) }))
            && ({
                std_ctype_char_::is_2(
                    LvalueRef::bind((kinds).clone()),
                    8192 as u16,
                    ({ char_traits_to_char_type_73(LvalueRef::bind(c.as_pointer())) }) as i8,
                )
            })
        {
            let __rhs = {
                std_basic_streambuf_char__Tr_::snextc(LvalueRef::bind({
                    std_basic_ios_char__Tr_::rdbuf_16(LvalueRef::bind(
                        field!(this, __vbase_ptr).cloned(),
                    ))
                }))
            };
            (*c.borrow_mut()) = __rhs;
        }
        return if { std_basic_istream_char__Tr_::__is_end({ *c.borrow() }) } {
            eofbit_75.with(|rc| *rc.borrow())
        } else {
            goodbit_158.with(|rc| *rc.borrow())
        };
    }
    fn constructor_2(this: Ptr<Self>) {
        Self::constructor_2_base(this, true)
    }
    fn constructor_2_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__Tr_::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(&std_basic_istream_char__Tr_::__VTABLE_0));
        field!(this, count_).write(0_isize);
        {
            std_basic_ios_char__Tr_::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                Ptr::<std_basic_streambuf_char__Tr_>::null(),
            )
        };
    }
}
impl Destructible for std_basic_istream_char__Tr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(&std_basic_istream_char__Tr_::__VTABLE_0));
        field!(this, count_).write(0_isize);
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn operator_shr_85(
    in_: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    text: LvalueRef<Vec<i8>>,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let in_ = in_.as_pointer();
    let text = text.as_pointer();
    let mut n: isize = {
        std_ios_base::width_11(LvalueRef::bind(field_ptr!(
            field!(in_, __vbase_ptr).cloned(),
            __base
        )))
    };
    {
        std_basic_istream_char__std_char_traits_char__::__get_word_41_class__lambda_at_istream_718_1__class__lambda_at_istream_718_1_ ( LvalueRef::bind((in_ ).clone()) ,   if   n > 0_isize   {   n as i64   } else { <i64 >::MAX } as isize   , lambda! ( { let text : Ptr< Vec<i8> > = (text ).clone() ;
} , | | { text.with_mut(|__b0| {(*__b0).clear(); (*__b0).push(0)}) ;
} ) , lambda! ( { let text : Ptr< Vec<i8> > = (text ).clone() ;
} , | mut c : i8 , | { { let mut __tmp_97 = { c  }; text.with_mut(|__b0| {(*__b0).pop(); (*__b0).push( __tmp_97  ); (*__b0).push(0)}) } ;
} ) , )
    };
    return LvalueRef::bind((in_).clone());
}
pub fn getline_87(
    in_: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    text: LvalueRef<Vec<i8>>,
    mut delimiter: i8,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let in_ = in_.as_pointer();
    let text = text.as_pointer();
    {
        std_basic_istream_char__std_char_traits_char__::__get_line_42_class_std_basic_string_char_(
            LvalueRef::bind((in_).clone()),
            LvalueRef::bind((text).clone()),
            delimiter,
        )
    };
    return LvalueRef::bind((in_).clone());
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(296)]
pub struct std_basic_iostream_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(104)]
    pub __base: std_basic_istream_char__std_char_traits_char__,
    #[offset(200)]
    #[byte_size(96)]
    pub __base_1: std_basic_ostream_char__std_char_traits_char__,
}
impl std_basic_iostream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_iostream_char__std_char_traits_char__>(c"Sd"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_iostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_iostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_ostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_istream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_iostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_iostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_iostream_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_iostream_char__std_char_traits_char__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_iostream_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_iostream_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_iostream_char__std_char_traits_char__ {}
#[derive(TypeTraits, CppRecord)]
#[byte_size(296)]
pub struct std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    #[offset(96)]
    #[byte_size(104)]
    pub __base: std_basic_istream_wchar_t__std_char_traits_wchar_t__,
    #[offset(200)]
    #[byte_size(96)]
    pub __base_1: std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
}
impl std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_iostream_wchar_t__std_char_traits_wchar_t__>(
            c"St14basic_iostreamIwSt11char_traitsIwEE",
        ),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_iostream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_iostream_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_istream_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_wchar_t__std_char_traits_wchar_t__,
                    std_basic_iostream_wchar_t__std_char_traits_wchar_t__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_wchar_t__std_char_traits_wchar_t__,
                    std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
                )>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
                    std_basic_iostream_wchar_t__std_char_traits_wchar_t__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
                    std_basic_istream_wchar_t__std_char_traits_wchar_t__,
                )>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_iostream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner::<
                std_basic_iostream_wchar_t__std_char_traits_wchar_t__,
            >(
                &(__this).derived_ptr::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
                    offset_of_field!(std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    fn delete_virtual(__p: Ptr<std_basic_iostream_wchar_t__std_char_traits_wchar_t__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    fn destroy_virtual(this: LvalueRef<std_basic_iostream_wchar_t__std_char_traits_wchar_t__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {}
#[derive(TypeTraits, CppRecord)]
#[byte_size(296)]
pub struct std_basic_iostream_char__Tr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__Tr_>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__Tr_>,
    #[offset(96)]
    #[byte_size(104)]
    pub __base: std_basic_istream_char__Tr_,
    #[offset(200)]
    #[byte_size(96)]
    pub __base_1: std_basic_ostream_char__Tr_,
}
impl std_basic_iostream_char__Tr_ {
    const __VTABLE_0: std_ios_base_VTable =
        std_ios_base_VTable {
            __type: TypeInfo::of::<std_basic_iostream_char__Tr_>(c"St14basic_iostreamIc2TrE"),
            __cast: |__this, __type| {
                let __p = VirtualBase::<std_basic_ios_char__Tr_>::owner::<
                    std_basic_iostream_char__Tr_,
                >(&(__this).derived_ptr::<std_basic_ios_char__Tr_>(
                    offset_of_field!(std_basic_ios_char__Tr_, __base),
                ));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std_basic_iostream_char__Tr_>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std_basic_istream_char__Tr_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                if __type == ::std::any::TypeId::of::<std_basic_ios_char__Tr_>() {
                    return Some(Box::new(
                        (__p)
                            .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                            .clone(),
                    ));
                }
                if __type == ::std::any::TypeId::of::<std_basic_ostream_char__Tr_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                    ));
                }
                if __type
                    == ::std::any::TypeId::of::<(
                        std_basic_istream_char__Tr_,
                        std_basic_iostream_char__Tr_,
                    )>()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<(
                        std_basic_istream_char__Tr_,
                        std_basic_ostream_char__Tr_,
                    )>()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                    ));
                }
                if __type
                    == ::std::any::TypeId::of::<(
                        std_basic_ostream_char__Tr_,
                        std_basic_iostream_char__Tr_,
                    )>()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<(
                        std_basic_ostream_char__Tr_,
                        std_basic_istream_char__Tr_,
                    )>()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = VirtualBase::<std_basic_ios_char__Tr_>::owner::<
                    std_basic_iostream_char__Tr_,
                >(&(__this).derived_ptr::<std_basic_ios_char__Tr_>(
                    offset_of_field!(std_basic_ios_char__Tr_, __base),
                ));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = VirtualBase::<std_basic_ios_char__Tr_>::owner::<
                    std_basic_iostream_char__Tr_,
                >(&(__this).derived_ptr::<std_basic_ios_char__Tr_>(
                    offset_of_field!(std_basic_ios_char__Tr_, __base),
                ));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
        };
}
impl std_basic_iostream_char__Tr_ {
    fn delete_virtual(__p: Ptr<std_basic_iostream_char__Tr_>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_iostream_char__Tr_ {
    fn destroy_virtual(this: LvalueRef<std_basic_iostream_char__Tr_>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_iostream_char__Tr_ {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct std___cpp2rust_stdio_buffer_char_ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    #[offset(64)]
    #[byte_size(8)]
    file_: Ptr<CFile>,
    #[offset(72)]
    last_: i32,
}
impl std___cpp2rust_stdio_buffer_char_ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<std___cpp2rust_stdio_buffer_char_>(
                c"St23__cpp2rust_stdio_bufferIcE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                    offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_stdio_buffer_char_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                    offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                    offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            imbue: |__this, __a0| {
                std_basic_streambuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::setbuf(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| {
                std_basic_streambuf_char__std_char_traits_char__::seekoff(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::seekpos(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| {
                std___cpp2rust_stdio_buffer_char_::sync(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                        offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                    ),
                ))
            },
            showmanyc: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::showmanyc(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            xsgetn: |__this, __a0, __a1| {
                std___cpp2rust_stdio_buffer_char_::xsgetn(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                            offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                        ),
                    ),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| {
                std___cpp2rust_stdio_buffer_char_::underflow(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                        offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                    ),
                ))
            },
            uflow: |__this| {
                std___cpp2rust_stdio_buffer_char_::uflow(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                        offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                    ),
                ))
            },
            pbackfail: |__this, __a0| {
                std___cpp2rust_stdio_buffer_char_::pbackfail(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                            offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                        ),
                    ),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| {
                std___cpp2rust_stdio_buffer_char_::xsputn(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                            offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                        ),
                    ),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| {
                std___cpp2rust_stdio_buffer_char_::overflow(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                            offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                        ),
                    ),
                    __a0,
                )
            },
        };
    pub fn sync_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn xsgetn_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::xsgetn_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn underflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn uflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn pbackfail_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>, __a0: i32) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::pbackfail_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn xsputn_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::xsputn_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn overflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>, __a0: i32) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_stdio_buffer_char_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    pub fn constructor_1(this: Ptr<Self>, mut file: Ptr<CFile>) {
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        field!(this, file_).write((file).clone());
        field!(this, last_).write(-1_i32);
    }
    fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if libcc2rs::c_fflush(field!(this, file_).cloned()) == 0 {
            0
        } else {
            -1_i32
        };
    }
    fn xsgetn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut read: isize = (libcc2rs::c_fread(
            (chars).to_any(),
            1_usize,
            n as usize,
            field!(this, file_).cloned(),
        )) as isize;
        field!(this, last_).write(if read > 0_isize {
            ((elem!(chars, read - 1_isize).read()) as u8) as i32
        } else {
            -1_i32
        });
        return read;
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let mut c: i32 = (field!(this, file_).cloned()).getc();
        return if c == (-1_i32) {
            -1_i32
        } else {
            (field!(this, file_).cloned()).with_mut(|__f| __f.ungetc(c))
        };
    }
    fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let __rhs = (field!(this, file_).cloned()).getc();
        field!(this, last_).write(__rhs);
        return field!(this, last_).read();
    }
    fn pbackfail(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_pointer();
        let mut back: i32 = if c == (-1_i32) {
            field!(this, last_).read()
        } else {
            c
        };
        field!(this, last_).write(-1_i32);
        return if back == (-1_i32) {
            -1_i32
        } else {
            (field!(this, file_).cloned()).with_mut(|__f| __f.ungetc(back))
        };
    }
    fn xsputn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        return (libcc2rs::c_fwrite(
            (chars).to_any(),
            1_usize,
            n as usize,
            field!(this, file_).cloned(),
        )) as isize;
    }
    fn overflow(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_pointer();
        if c == (-1_i32) {
            return if libcc2rs::c_fflush(field!(this, file_).cloned()) == 0 {
                0
            } else {
                -1_i32
            };
        }
        return match (field!(this, file_).cloned()).write_stream(&[(c) as u8]) {
            1 => (c) as u8 as i32,
            _ => -1,
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_stdio_buffer_char_>>,
    ) {
        let _a0 = _a0.const_cast();
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        field!(this, file_).write(field!(_a0, file_).cloned());
        field!(this, last_).write(field!(_a0, last_).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_stdio_buffer_char_>) {
        let _a0 = _a0.as_pointer();
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        field!(this, file_).write({ (*_a0.upgrade().deref()).file_.clone() });
        field!(this, last_).write({ (*_a0.upgrade().deref()).last_ });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct std___cpp2rust_stdio_buffer_wchar_t_ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    #[offset(64)]
    #[byte_size(8)]
    file_: Ptr<CFile>,
    #[offset(72)]
    last_: u32,
}
impl std___cpp2rust_stdio_buffer_wchar_t_ {
    const __VTABLE_0: std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable =
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable {
            __type: TypeInfo::of::<std___cpp2rust_stdio_buffer_wchar_t_>(
                c"St23__cpp2rust_stdio_bufferIwE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_stdio_buffer_wchar_t_>(
                    offset_of_field!(std___cpp2rust_stdio_buffer_wchar_t_, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_stdio_buffer_wchar_t_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_stdio_buffer_wchar_t_>(
                    offset_of_field!(std___cpp2rust_stdio_buffer_wchar_t_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_stdio_buffer_wchar_t_>(
                    offset_of_field!(std___cpp2rust_stdio_buffer_wchar_t_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            imbue: |__this, __a0| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::imbue(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::setbuf(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::seekoff(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::seekpos(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| {
                std___cpp2rust_stdio_buffer_wchar_t_::sync(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_wchar_t_>(
                        offset_of_field!(std___cpp2rust_stdio_buffer_wchar_t_, __base),
                    ),
                ))
            },
            showmanyc: |__this| {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::showmanyc(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            xsgetn: |__this, __a0, __a1| {
                std___cpp2rust_stdio_buffer_wchar_t_::xsgetn(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_wchar_t_>(
                            offset_of_field!(std___cpp2rust_stdio_buffer_wchar_t_, __base),
                        ),
                    ),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| {
                std___cpp2rust_stdio_buffer_wchar_t_::underflow(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_wchar_t_>(
                        offset_of_field!(std___cpp2rust_stdio_buffer_wchar_t_, __base),
                    ),
                ))
            },
            uflow: |__this| {
                std___cpp2rust_stdio_buffer_wchar_t_::uflow(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_wchar_t_>(
                        offset_of_field!(std___cpp2rust_stdio_buffer_wchar_t_, __base),
                    ),
                ))
            },
            pbackfail: |__this, __a0| {
                std___cpp2rust_stdio_buffer_wchar_t_::pbackfail(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_wchar_t_>(
                            offset_of_field!(std___cpp2rust_stdio_buffer_wchar_t_, __base),
                        ),
                    ),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| {
                std___cpp2rust_stdio_buffer_wchar_t_::xsputn(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_wchar_t_>(
                            offset_of_field!(std___cpp2rust_stdio_buffer_wchar_t_, __base),
                        ),
                    ),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| {
                std___cpp2rust_stdio_buffer_wchar_t_::overflow(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_wchar_t_>(
                            offset_of_field!(std___cpp2rust_stdio_buffer_wchar_t_, __base),
                        ),
                    ),
                    __a0,
                )
            },
        };
    pub fn sync_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_wchar_t_>) -> i32 {
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sync_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn xsgetn_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_wchar_t_>,
        __a0: Ptr<i32>,
        __a1: isize,
    ) -> isize {
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::xsgetn_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn underflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_wchar_t_>) -> u32 {
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::underflow_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn uflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_wchar_t_>) -> u32 {
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::uflow_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn pbackfail_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_wchar_t_>,
        __a0: u32,
    ) -> u32 {
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pbackfail_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn xsputn_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_wchar_t_>,
        __a0: Ptr<i32>,
        __a1: isize,
    ) -> isize {
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::xsputn_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn overflow_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_wchar_t_>,
        __a0: u32,
    ) -> u32 {
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl std___cpp2rust_stdio_buffer_wchar_t_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_stdio_buffer_wchar_t_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_stdio_buffer_wchar_t_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_wchar_t_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_stdio_buffer_wchar_t_ {
    pub fn constructor_1(this: Ptr<Self>, mut file: Ptr<CFile>) {
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::constructor_1(field_ptr!(
            this, __base
        ));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_wchar_t_::__VTABLE_0));
        field!(this, file_).write((file).clone());
        field!(this, last_).write(4294967295_u32);
    }
    fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if libcc2rs::c_fflush(field!(this, file_).cloned()) == 0 {
            0
        } else {
            -1_i32
        };
    }
    fn xsgetn(this: LvalueRef<Self>, mut chars: Ptr<i32>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut read: isize = 0_isize;
        'loop_: while read < n {
            let mut c: u32 =
                { std___cpp2rust_stdio_buffer_wchar_t_::uflow(LvalueRef::bind(this.clone())) };
            if c == (4294967295_u32) {
                break;
            }
            elem!(chars, read).write(c as i32);
            read.prefix_inc();
        }
        return read;
    }
    fn underflow(this: LvalueRef<Self>) -> u32 {
        let this = this.as_pointer();
        let mut c: u32 = { getwc_44(field!(this, file_).cloned()) };
        return if c == (4294967295_u32) {
            4294967295_u32
        } else {
            libcc2rs::c_ungetwc(c, field!(this, file_).cloned())
        };
    }
    fn uflow(this: LvalueRef<Self>) -> u32 {
        let this = this.as_pointer();
        let __rhs = { getwc_44(field!(this, file_).cloned()) };
        field!(this, last_).write(__rhs);
        return field!(this, last_).read();
    }
    fn pbackfail(this: LvalueRef<Self>, mut c: u32) -> u32 {
        let this = this.as_pointer();
        let mut back: u32 = if c == (4294967295_u32) {
            field!(this, last_).read()
        } else {
            c
        };
        field!(this, last_).write(4294967295_u32);
        return if back == (4294967295_u32) {
            4294967295_u32
        } else {
            libcc2rs::c_ungetwc(back, field!(this, file_).cloned())
        };
    }
    fn xsputn(this: LvalueRef<Self>, mut chars: Ptr<i32>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut written: isize = 0_isize;
        'loop_: while (written < n)
            && (libcc2rs::c_fputwc(elem!(chars, written).read(), field!(this, file_).cloned())
                != (4294967295_u32))
        {
            written.prefix_inc();
        }
        return written;
    }
    fn overflow(this: LvalueRef<Self>, mut c: u32) -> u32 {
        let this = this.as_pointer();
        if c == (4294967295_u32) {
            return if libcc2rs::c_fflush(field!(this, file_).cloned()) == 0 {
                0_u32
            } else {
                4294967295_u32
            };
        }
        return libcc2rs::c_fputwc(c as i32, field!(this, file_).cloned());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_stdio_buffer_wchar_t_>>,
    ) {
        let _a0 = _a0.const_cast();
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_wchar_t_::__VTABLE_0));
        field!(this, file_).write(field!(_a0, file_).cloned());
        field!(this, last_).write(field!(_a0, last_).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_stdio_buffer_wchar_t_>) {
        let _a0 = _a0.as_pointer();
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_wchar_t_::__VTABLE_0));
        field!(this, file_).write({ (*_a0.upgrade().deref()).file_.clone() });
        field!(this, last_).write({ (*_a0.upgrade().deref()).last_ });
    }
}
thread_local!(
    pub static __cpp2rust_cin_buffer_194: Value<std___cpp2rust_stdio_buffer_char_> = {
        let __static: Value<std___cpp2rust_stdio_buffer_char_> = {
            let __v: Value<std___cpp2rust_stdio_buffer_char_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_stdio_buffer_char_::constructor_1(__v.as_pointer(), libcc2rs::c_stdin());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                __cpp2rust_cin_buffer_194.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static __cpp2rust_cout_buffer_196: Value<std___cpp2rust_stdio_buffer_char_> = {
        let __static: Value<std___cpp2rust_stdio_buffer_char_> = {
            let __v: Value<std___cpp2rust_stdio_buffer_char_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_stdio_buffer_char_::constructor_1(
                __v.as_pointer(),
                libcc2rs::c_stdout(),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                __cpp2rust_cout_buffer_196.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static __cpp2rust_wcout_buffer_198: Value<std___cpp2rust_stdio_buffer_wchar_t_> = {
        let __static: Value<std___cpp2rust_stdio_buffer_wchar_t_> = {
            let __v: Value<std___cpp2rust_stdio_buffer_wchar_t_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_stdio_buffer_wchar_t_::constructor_1(
                __v.as_pointer(),
                libcc2rs::c_stdout(),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                __cpp2rust_wcout_buffer_198.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(move_assign)]
#[byte_size(200)]
pub struct std___cpp2rust_standard_input_char_ {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(104)]
    pub __base: std_basic_istream_char__std_char_traits_char__,
}
impl std___cpp2rust_standard_input_char_ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_standard_input_char_>(
            c"St25__cpp2rust_standard_inputIcE",
        ),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std___cpp2rust_standard_input_char_,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_standard_input_char_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std___cpp2rust_standard_input_char_,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std___cpp2rust_standard_input_char_,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std___cpp2rust_standard_input_char_,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std___cpp2rust_standard_input_char_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_standard_input_char_>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_standard_input_char_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_standard_input_char_>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_standard_input_char_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
        mut output: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        Self::constructor_1_base(this, true, buffer, output)
    }
    pub fn constructor_1_base(
        this: Ptr<Self>,
        __complete: bool,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
        mut output: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_istream_char__std_char_traits_char__::constructor_1_base(
            field_ptr!(this, __base),
            false,
            (buffer).clone(),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(&std___cpp2rust_standard_input_char_::__VTABLE_0));
        {
            std_basic_ios_char__std_char_traits_char__::tie_15(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                (output).clone(),
            )
        };
    }
}
thread_local!(
    pub static cout_199: Value<std_basic_ostream_char__std_char_traits_char__> = {
        let __static: Value<std_basic_ostream_char__std_char_traits_char__> = {
            let __v: Value<std_basic_ostream_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_ostream_char__std_char_traits_char__::constructor_1(
                __v.as_pointer(),
                field_ptr!(__cpp2rust_cout_buffer_196.with(|v| v.as_pointer()), __base),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                cout_199.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static __cpp2rust_cin_200: Value<std___cpp2rust_standard_input_char_> = {
        let __static: Value<std___cpp2rust_standard_input_char_> = {
            let __v: Value<std___cpp2rust_standard_input_char_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_standard_input_char_::constructor_1(
                __v.as_pointer(),
                field_ptr!(__cpp2rust_cin_buffer_194.with(|v| v.as_pointer()), __base),
                cout_199.with(|v| v.as_pointer()),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                __cpp2rust_cin_200.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static cin_201: Ptr<std_basic_istream_char__std_char_traits_char__> =
        field_ptr!(__cpp2rust_cin_200.with(|v| v.as_pointer()), __base);
);
thread_local!(
    pub static wcout_202: Value<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> = {
        let __static: Value<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> = {
            let __v: Value<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_ostream_wchar_t__std_char_traits_wchar_t__::constructor_1(
                __v.as_pointer(),
                field_ptr!(__cpp2rust_wcout_buffer_198.with(|v| v.as_pointer()), __base),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                wcout_202.with(Value::clone).as_pointer(),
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
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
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
        field!(this, __link_).write(field!(other, __link_).cloned());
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
impl std___cpp2rust_list_iterator_int__true_ {
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_203(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_204(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_205(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_list_int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone()))
        };
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone()))
        };
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(field!(this, end_).cloned(), next).cloned(),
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
                field!(this, end_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, size_).read() == 0_usize;
    }
    pub fn front_36(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            (field!(field!(this, end_).cloned(), next).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> =
            field!(field!(this, end_).cloned(), next).cloned();
        'loop_: while { (link).clone() } != { field!(this, end_).cloned() } {
            let mut next: Ptr<std___cpp2rust_list_link> = field!(link, next).cloned();
            {
                std_list_int__std_allocator_int__::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                            std___cpp2rust_list_node_int_,
                            __base
                        ))
                    }),
                )
            };
            link = (next).clone();
        }
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
    }
    pub fn splice_58(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        other: LvalueRef<std_list_int__std_allocator_int__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                temporary!(__tmp_98: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_99: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    std_list_int__std_allocator_int__::splice_62(
                        LvalueRef::bind(this.clone()),
                        (position).clone(),
                        LvalueRef::bind((other).clone()),
                        {
                            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_98 = Rc::new(RefCell::new({
                                        std_list_int__std_allocator_int__::begin_19(
                                            LvalueRef::bind((other).clone()),
                                        )
                                    }))
                                )),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        {
                            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_99 = Rc::new(RefCell::new({
                                        std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                            (other).clone(),
                                        ))
                                    }))
                                )),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                    )
                }
            };
        }
    }
    pub fn splice_60(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        other: LvalueRef<std_list_int__std_allocator_int__>,
        mut element: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({ (position.__link_).clone() } != { (element.__link_).clone() })
            && ({ (position.__link_).clone() } != { field!(element.__link_, next).cloned() })
        {
            {
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_int__std_allocator_int__::__unlink(
                            LvalueRef::bind((other).clone()),
                            (element.__link_).clone(),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            };
        }
    }
    pub fn splice_62(
        this: LvalueRef<Self>,
        position: std___cpp2rust_list_iterator_int__true_,
        other: LvalueRef<std_list_int__std_allocator_int__>,
        first: std___cpp2rust_list_iterator_int__true_,
        last: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let position: Value<std___cpp2rust_list_iterator_int__true_> =
            Rc::new(RefCell::new(position));
        let first: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(last));
        if {
            operator_eq_203(
                LvalueRef::bind(position.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            return;
        }
        'loop_: while {
            operator_ne_204(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            let mut link: Ptr<std___cpp2rust_list_link> = { (*first.borrow()).__link_.clone() };
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
            {
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this.clone()),
                    { (*position.borrow()).__link_.clone() },
                    ({
                        std_list_int__std_allocator_int__::__unlink(
                            LvalueRef::bind((other).clone()),
                            (link).clone(),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            };
        }
    }
    pub fn sort(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_int__std_allocator_int__::sort_73_struct_std_less_int_(
                LvalueRef::bind(this.clone()),
                <std_less_int_>::default(),
            )
        };
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_int_>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_15(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        };
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, end_).cloned(), next).write(field!(this, end_).cloned());
        field!(field!(this, end_).cloned(), previous).write(field!(this, end_).cloned());
        field!(this, size_).write(0_usize);
    }
    fn __link(
        this: LvalueRef<Self>,
        mut next: Ptr<std___cpp2rust_list_link>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(field!(next, previous).cloned());
        field!(field!(next, previous).cloned(), next).write((link).clone());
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
    fn __unlink(
        this: LvalueRef<Self>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        field!(field!(link, previous).cloned(), next).write(field!(link, next).cloned());
        field!(field!(link, next).cloned(), previous).write(field!(link, previous).cloned());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return (link).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                std___cpp2rust_list_node_int_,
                __base
            ))
        });
    }
    pub fn merge_70_struct_std_less_int_(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_int__std_allocator_int__>,
        compare: std_less_int_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let compare: Value<std_less_int_> = Rc::new(RefCell::new(compare));
        if this == (other) {
            return;
        }
        let position: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new({
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this.clone()))
        }));
        'loop_: while {
            temporary!(__tmp_100: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_100 = Rc::new(RefCell::new({
                        std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this.clone()))
                    }))
                );
                operator_ne_205(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_100.as_pointer()),
                )
            }) && (!({
                std_list_int__std_allocator_int__::empty(LvalueRef::bind((other).clone()))
            }))
        } {
            if {
                std_less_int_::operator_call(
                    LvalueRef::bind(compare.as_pointer()),
                    LvalueRef::bind(
                        ({
                            std_list_int__std_allocator_int__::front_36(LvalueRef::bind(
                                (other).clone(),
                            ))
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_list_iterator_int__false_::operator_deref(
                                LvalueRef::bind(position.as_pointer()),
                            )
                        })
                        .as_pointer(),
                    ),
                )
            } {
                {
                    temporary!(__tmp_101: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        std_list_int__std_allocator_int__::splice_60(
                            LvalueRef::bind(this.clone()),
                            {
                                let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                    __v.as_pointer(),
                                    LvalueRef::bind(position.as_pointer()),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            },
                            LvalueRef::bind((other).clone()),
                            {
                                let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                    __v.as_pointer(),
                                    LvalueRef::bind(temporary!(
                                        __tmp_101 = Rc::new(RefCell::new({
                                            std_list_int__std_allocator_int__::begin_19(
                                                LvalueRef::bind((other).clone()),
                                            )
                                        }))
                                    )),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            },
                        )
                    }
                };
            } else {
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    position.as_pointer(),
                ));
            }
        }
        {
            temporary!(__tmp_102: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::splice_58(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_102 = Rc::new(RefCell::new({
                                    std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                        this.clone(),
                                    ))
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    LvalueRef::bind((other).clone()),
                )
            }
        };
    }
    pub fn sort_73_struct_std_less_int_(this: LvalueRef<Self>, mut compare: std_less_int_) {
        let this = this.as_pointer();
        if field!(this, size_).read() < 2_usize {
            return;
        }
        object!(
            half,
            std_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(field_ptr!(
                this, allocator_
            )))
        );
        let middle: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new({
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this.clone()))
        }));
        {
            let mut i: usize = (field!(this, size_).read()).wrapping_div(2_usize);
            'loop_: while i > 0_usize {
                'for_body: {
                    std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                        middle.as_pointer(),
                    ));
                }
                i.prefix_dec();
            }
        }
        {
            temporary!(__tmp_103: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_104: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::splice_62(
                    LvalueRef::bind(half.as_pointer()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_103 = Rc::new(RefCell::new({
                                    std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                        half.as_pointer(),
                                    ))
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    LvalueRef::bind((this).clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(middle.as_pointer()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_104 = Rc::new(RefCell::new({
                                    std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                        this.clone(),
                                    ))
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            }
        };
        let rest: Value<Rest_206> = Rc::new(RefCell::new(Rest_206 {
            self_: (this).clone(),
            half: half.as_pointer(),
        }));
        let _dtor_rest = DestroyGuard::new(&rest);
        {
            std_list_int__std_allocator_int__::sort_73_struct_std_less_int_(
                LvalueRef::bind(this.clone()),
                compare,
            )
        };
        {
            std_list_int__std_allocator_int__::sort_73_struct_std_less_int_(
                LvalueRef::bind(half.as_pointer()),
                compare,
            )
        };
        {
            std_list_int__std_allocator_int__::merge_70_struct_std_less_int_(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(half.as_pointer()),
                compare,
            )
        };
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, end_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct Rest_206 {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<std_list_int__std_allocator_int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub half: Ptr<std_list_int__std_allocator_int__>,
}
impl Destructible for Rest_206 {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_105: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::splice_58(
                    LvalueRef::bind((field!(this, self_).cloned()).clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_105 = Rc::new(RefCell::new({
                                    std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                        (field!(this, self_).cloned()).clone(),
                                    ))
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    LvalueRef::bind((field!(this, half).cloned()).clone()),
                )
            }
        };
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(field_ptr!(this, value), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let key = key.as_pointer();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.read());
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(args.read());
        };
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
pub fn __cpp2rust_tree_next_207(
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
pub fn __cpp2rust_tree_previous_208(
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
pub fn __cpp2rust_tree_replace_209(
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
pub fn __cpp2rust_tree_rotate_left_210(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_209((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_211(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_209((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_212(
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
                    __cpp2rust_tree_rotate_left_210((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_211((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_211((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_210((header).clone(), (grandparent).clone())
            };
        }
    }
    field!(field!(header, parent).cloned(), red).write(false);
}
pub fn __cpp2rust_tree_is_black_213(mut link: Ptr<std___cpp2rust_tree_link>) -> bool {
    return ((link).is_null()) || (!(field!(link, red).read()));
}
pub fn __cpp2rust_tree_erase_214(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    if { (link).clone() } == { field!(header, left).cloned() } {
        let __rhs = if { field!(header, left).cloned() } == { field!(header, right).cloned() } {
            (header).clone()
        } else {
            { __cpp2rust_tree_next_207((link).clone()) }
        };
        field!(header, left).write(__rhs);
        if { field!(header, left).cloned() } == { (header).clone() } {
            field!(header, right).write((header).clone());
        }
    } else if { (link).clone() } == { field!(header, right).cloned() } {
        let __rhs = { __cpp2rust_tree_previous_208((link).clone()) };
        field!(header, right).write(__rhs);
    }
    let mut child: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
    let mut parent: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
    let mut was_black: bool = false;
    if ((field!(link, left).cloned()).is_null()) || ((field!(link, right).cloned()).is_null()) {
        child = if !((field!(link, left).cloned()).is_null()) {
            field!(link, left).cloned()
        } else {
            field!(link, right).cloned()
        };
        parent = field!(link, parent).cloned();
        was_black = !(field!(link, red).read());
        {
            __cpp2rust_tree_replace_209((header).clone(), (link).clone(), (child).clone())
        };
    } else {
        let mut next: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
        'loop_: while !((field!(next, left).cloned()).is_null()) {
            next = field!(next, left).cloned();
        }
        child = field!(next, right).cloned();
        was_black = !(field!(next, red).read());
        if { field!(next, parent).cloned() } == { (link).clone() } {
            parent = (next).clone();
        } else {
            parent = field!(next, parent).cloned();
            {
                __cpp2rust_tree_replace_209((header).clone(), (next).clone(), (child).clone())
            };
            field!(next, right).write(field!(link, right).cloned());
            field!(field!(next, right).cloned(), parent).write((next).clone());
        }
        ({ __cpp2rust_tree_replace_209((header).clone(), (link).clone(), (next).clone()) });
        field!(next, left).write(field!(link, left).cloned());
        field!(field!(next, left).cloned(), parent).write((next).clone());
        field!(next, red).write(field!(link, red).read());
    }
    if !(was_black) {
        return;
    }
    'loop_: while ({ (child).clone() } != { field!(header, parent).cloned() })
        && ({ __cpp2rust_tree_is_black_213((child).clone()) })
    {
        if { (child).clone() } == { field!(parent, left).cloned() } {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = field!(parent, right).cloned();
            if field!(sibling, red).read() {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                {
                    __cpp2rust_tree_rotate_left_210((header).clone(), (parent).clone())
                };
                sibling = field!(parent, right).cloned();
            }
            if ({ __cpp2rust_tree_is_black_213(field!(sibling, left).cloned()) })
                && ({ __cpp2rust_tree_is_black_213(field!(sibling, right).cloned()) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = field!(parent, parent).cloned();
                continue 'loop_;
            }
            if { __cpp2rust_tree_is_black_213(field!(sibling, right).cloned()) } {
                field!(field!(sibling, left).cloned(), red).write(false);
                field!(sibling, red).write(true);
                {
                    __cpp2rust_tree_rotate_right_211((header).clone(), (sibling).clone())
                };
                sibling = field!(parent, right).cloned();
            }
            field!(sibling, red).write(field!(parent, red).read());
            field!(parent, red).write(false);
            field!(field!(sibling, right).cloned(), red).write(false);
            {
                __cpp2rust_tree_rotate_left_210((header).clone(), (parent).clone())
            };
        } else {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = field!(parent, left).cloned();
            if field!(sibling, red).read() {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                {
                    __cpp2rust_tree_rotate_right_211((header).clone(), (parent).clone())
                };
                sibling = field!(parent, left).cloned();
            }
            if ({ __cpp2rust_tree_is_black_213(field!(sibling, left).cloned()) })
                && ({ __cpp2rust_tree_is_black_213(field!(sibling, right).cloned()) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = field!(parent, parent).cloned();
                continue 'loop_;
            }
            if { __cpp2rust_tree_is_black_213(field!(sibling, left).cloned()) } {
                field!(field!(sibling, right).cloned(), red).write(false);
                field!(sibling, red).write(true);
                {
                    __cpp2rust_tree_rotate_left_210((header).clone(), (sibling).clone())
                };
                sibling = field!(parent, left).cloned();
            }
            field!(sibling, red).write(field!(parent, red).read());
            field!(parent, red).write(false);
            field!(field!(sibling, left).cloned(), red).write(false);
            {
                __cpp2rust_tree_rotate_right_211((header).clone(), (parent).clone())
            };
        }
        break;
    }
    if !((child).is_null()) {
        field!(child, red).write(false);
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
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_207(field!(this, __link_).cloned()) };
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
        let __rhs = { __cpp2rust_tree_next_207(field!(this, __link_).cloned()) };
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
        field!(this, __link_).write(field!(other, __link_).cloned());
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
pub fn operator_eq_215(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_216(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_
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
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_18 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , compare_) ).bind_lvalue(), (field_ptr!(other , compare_) ).bind_lvalue()) ;
  { __cpp2rust_swap_allocators_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
} pub fn insert_38 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > , value: RvalueRef<(Value<i32>, Value<i32>) >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_41 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , value: RvalueRef<(Value<i32>, Value<i32>) >, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let value = value.as_pointer(); return   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , hint ,   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }   ;
} pub fn extract_51 ( this: LvalueRef<Self> , __return: Ptr< std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::find_56 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   )) ;
;
;
if { temporary!(__tmp_106: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_106 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))); operator_eq_215 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_106.as_pointer() ) , ) }   } { __return .write ( <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() ) ;
return ;
;
} std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_2(__return.clone(),   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__detach ( LvalueRef::bind(this.clone()) , { (*position.borrow()) . __link_ .clone() } , ) }   , LvalueRef::bind(field_ptr!(this , allocator_) )) ;
return ;
;
} pub fn insert_53 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , node: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let node = node.as_pointer(); if   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::empty ( LvalueRef::bind((node ).clone()) , ) }   { return   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ;
} { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( (  { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::value ( LvalueRef::bind((node ).clone()) , ) }   ).as_pointer() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { return   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( (  { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::value ( LvalueRef::bind((node ).clone()) , ) }   ).as_pointer() ) , ) }   ).const_cast() ) , ) }   ;
} return   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , parent ,   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::__release ( LvalueRef::bind((node ).clone()) , ) }   , ) }   ;
} panic!("ub: non-void function does not return a value") } pub fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__find_83_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.as_pointer();   { __cpp2rust_tree_erase_214 ( field!(this , header_).cloned() , (link ).clone() , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_107: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_107 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_216 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_107.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_108: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_108 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_208 ( (parent ).clone() , ) }   ;
} return if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_212 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_109: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_109,   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_109.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std___cpp2rust_mapped_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return   { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __find_83_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
return if (  { (bound ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (bound ).clone() , ) }   ).const_cast() ) , ) }   ) { field!(this , header_).cloned() } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_33 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_30 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ , }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::swap ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( field_ptr!(other , __base) ) , )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn emplace_8_int_int_0(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        value: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let value = value.as_pointer();
        {
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_17_int_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , )
        };
        return;
    }
    pub fn try_emplace_10_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let args = args.as_pointer();
        {
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_17_int_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , )
        };
        return;
    }
    pub fn insert_or_assign_12_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        value: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let value = value.as_pointer();
        let position: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> =
            Rc::new(RefCell::new({
                std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::find_56 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
            }));
        if {
            temporary!(__tmp_110: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_110 = Rc::new(RefCell::new({
                        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(field_ptr!(this , __base) ) , )
                    }))
                );
                operator_ne_216(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_110.as_pointer()),
                )
            }
        } {
            (*(*({
                std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                    LvalueRef::bind(position.as_pointer()),
                )
            })
            .upgrade()
            .deref())
            .1
            .borrow_mut()) = value.read();
            __return.write((
                Rc::new(RefCell::new({ (*position.borrow()).clone() })),
                Rc::new(RefCell::new(false)),
            ));
            return;
        }
        ({
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::emplace_8_int_int_0 ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_14_int(
        this: LvalueRef<Self>,
        mut _a0: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let args = args.as_pointer();
        return {
            temporary!(__tmp_111: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ( *( *temporary!(__tmp_111,   { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::__try_emplace_17_int_int ( LvalueRef::bind(this.clone()) , __tmp_111.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone()
        };
    }
    pub fn insert_or_assign_16_int(
        this: LvalueRef<Self>,
        mut _a0: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
        key: RvalueRef<i32>,
        value: RvalueRef<i32>,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let value = value.as_pointer();
        return {
            temporary!(__tmp_112: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ( *( *temporary!(__tmp_112,   { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::insert_or_assign_12_int ( LvalueRef::bind(this.clone()) , __tmp_112.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone()
        };
    }
    fn __try_emplace_17_int_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = {
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        };
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_113: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_113 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std___cpp2rust_mapped_int_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_113.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
        return;
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_queue_int__std_deque_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(40)]
    c: std_deque_int__std_allocator_int__,
}
impl std_queue_int__std_deque_int__std_allocator_int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_deque_int__std_allocator_int__::constructor_1(field_ptr!(this, c));
    }
    pub fn __container(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_deque_int__std_allocator_int__>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, c));
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
    ) {
        let _a0 = _a0.const_cast();
        std_deque_int__std_allocator_int__::constructor_7(
            field_ptr!(this, c),
            LvalueRef::bind(field_ptr!(_a0, c)),
        );
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        _a0: RvalueRef<std_queue_int__std_deque_int__std_allocator_int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std_deque_int__std_allocator_int__::constructor_9(
            field_ptr!(this, c),
            RvalueRef::bind(field_ptr!(_a0, c)),
        );
    }
}
pub fn operator_eq_217(
    a: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_eq_40(
            LvalueRef::bind(
                ({
                    std_queue_int__std_deque_int__std_allocator_int___::__container(
                        LvalueRef::bind((a).clone()),
                    )
                })
                .const_cast(),
            ),
            LvalueRef::bind(
                ({
                    std_queue_int__std_deque_int__std_allocator_int___::__container(
                        LvalueRef::bind((b).clone()),
                    )
                })
                .const_cast(),
            ),
        )
    };
}
pub fn operator_ne_218(
    a: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ operator_eq_217(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn operator_le_219(
    a: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_le_42(
            LvalueRef::bind(
                ({
                    std_queue_int__std_deque_int__std_allocator_int___::__container(
                        LvalueRef::bind((a).clone()),
                    )
                })
                .const_cast(),
            ),
            LvalueRef::bind(
                ({
                    std_queue_int__std_deque_int__std_allocator_int___::__container(
                        LvalueRef::bind((b).clone()),
                    )
                })
                .const_cast(),
            ),
        )
    };
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(120)]
pub struct std_basic_stringbuf_char__Tr__std_allocator_char__ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_basic_streambuf_char__Tr_,
    #[offset(64)]
    mode_: std__Ios_Openmode,
    #[offset(72)]
    #[byte_size(8)]
    buffer_: Ptr<i8>,
    #[offset(80)]
    size_: usize,
    #[offset(88)]
    #[byte_size(24)]
    data_: CxxVector<i8>,
    #[offset(112)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i8>,
}
impl std_basic_stringbuf_char__Tr__std_allocator_char__ {
    const __VTABLE_0: std_basic_streambuf_char__Tr__VTable = std_basic_streambuf_char__Tr__VTable {
        __type: TypeInfo::of::<std_basic_stringbuf_char__Tr__std_allocator_char__>(
            c"NSt7__cxx1115basic_stringbufIc2TrSaIcEEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_basic_stringbuf_char__Tr__std_allocator_char__>(
                offset_of_field!(std_basic_stringbuf_char__Tr__std_allocator_char__, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_stringbuf_char__Tr__std_allocator_char__>()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_basic_stringbuf_char__Tr__std_allocator_char__>(
                offset_of_field!(std_basic_stringbuf_char__Tr__std_allocator_char__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_basic_stringbuf_char__Tr__std_allocator_char__>(
                offset_of_field!(std_basic_stringbuf_char__Tr__std_allocator_char__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        imbue: |__this, __a0| {
            std_basic_streambuf_char__Tr_::imbue(LvalueRef::bind(__this.as_pointer()), __a0)
        },
        setbuf: |__this, __a0, __a1| {
            std_basic_stringbuf_char__Tr__std_allocator_char__::setbuf(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<std_basic_stringbuf_char__Tr__std_allocator_char__>(
                            offset_of_field!(
                                std_basic_stringbuf_char__Tr__std_allocator_char__,
                                __base
                            ),
                        ),
                ),
                __a0,
                __a1,
            )
        },
        seekoff: |__this, __a0, __a1, __a2| {
            std_basic_stringbuf_char__Tr__std_allocator_char__::seekoff(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<std_basic_stringbuf_char__Tr__std_allocator_char__>(
                            offset_of_field!(
                                std_basic_stringbuf_char__Tr__std_allocator_char__,
                                __base
                            ),
                        ),
                ),
                __a0,
                __a1,
                __a2,
            )
        },
        seekpos: |__this, __a0, __a1| {
            std_basic_stringbuf_char__Tr__std_allocator_char__::seekpos(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<std_basic_stringbuf_char__Tr__std_allocator_char__>(
                            offset_of_field!(
                                std_basic_stringbuf_char__Tr__std_allocator_char__,
                                __base
                            ),
                        ),
                ),
                __a0,
                __a1,
            )
        },
        sync: |__this| std_basic_streambuf_char__Tr_::sync(LvalueRef::bind(__this.as_pointer())),
        showmanyc: |__this| {
            std_basic_stringbuf_char__Tr__std_allocator_char__::showmanyc(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std_basic_stringbuf_char__Tr__std_allocator_char__>(
                        offset_of_field!(
                            std_basic_stringbuf_char__Tr__std_allocator_char__,
                            __base
                        ),
                    ),
            ))
        },
        xsgetn: |__this, __a0, __a1| {
            std_basic_streambuf_char__Tr_::xsgetn(LvalueRef::bind(__this.as_pointer()), __a0, __a1)
        },
        underflow: |__this| {
            std_basic_stringbuf_char__Tr__std_allocator_char__::underflow(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std_basic_stringbuf_char__Tr__std_allocator_char__>(
                        offset_of_field!(
                            std_basic_stringbuf_char__Tr__std_allocator_char__,
                            __base
                        ),
                    ),
            ))
        },
        uflow: |__this| std_basic_streambuf_char__Tr_::uflow(LvalueRef::bind(__this.as_pointer())),
        pbackfail: |__this, __a0| {
            std_basic_stringbuf_char__Tr__std_allocator_char__::pbackfail(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<std_basic_stringbuf_char__Tr__std_allocator_char__>(
                            offset_of_field!(
                                std_basic_stringbuf_char__Tr__std_allocator_char__,
                                __base
                            ),
                        ),
                ),
                __a0,
            )
        },
        xsputn: |__this, __a0, __a1| {
            std_basic_streambuf_char__Tr_::xsputn(LvalueRef::bind(__this.as_pointer()), __a0, __a1)
        },
        overflow: |__this, __a0| {
            std_basic_stringbuf_char__Tr__std_allocator_char__::overflow(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<std_basic_stringbuf_char__Tr__std_allocator_char__>(
                            offset_of_field!(
                                std_basic_stringbuf_char__Tr__std_allocator_char__,
                                __base
                            ),
                        ),
                ),
                __a0,
            )
        },
    };
    pub fn underflow_virtual(
        this: LvalueRef<std_basic_stringbuf_char__Tr__std_allocator_char__>,
    ) -> i32 {
        std_basic_streambuf_char__Tr_::underflow_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn showmanyc_virtual(
        this: LvalueRef<std_basic_stringbuf_char__Tr__std_allocator_char__>,
    ) -> isize {
        std_basic_streambuf_char__Tr_::showmanyc_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn pbackfail_virtual(
        this: LvalueRef<std_basic_stringbuf_char__Tr__std_allocator_char__>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__Tr_::pbackfail_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn overflow_virtual(
        this: LvalueRef<std_basic_stringbuf_char__Tr__std_allocator_char__>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__Tr_::overflow_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn setbuf_virtual(
        this: LvalueRef<std_basic_stringbuf_char__Tr__std_allocator_char__>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> Ptr<std_basic_streambuf_char__Tr_> {
        std_basic_streambuf_char__Tr_::setbuf_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn seekoff_virtual(
        this: LvalueRef<std_basic_stringbuf_char__Tr__std_allocator_char__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_char__Tr_::seekoff_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
            __a2,
        )
    }
    pub fn seekpos_virtual(
        this: LvalueRef<std_basic_stringbuf_char__Tr__std_allocator_char__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_char__Tr_::seekpos_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl std_basic_stringbuf_char__Tr__std_allocator_char__ {
    fn delete_virtual(__p: Ptr<std_basic_stringbuf_char__Tr__std_allocator_char__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_stringbuf_char__Tr__std_allocator_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_stringbuf_char__Tr__std_allocator_char__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_stringbuf_char__Tr__std_allocator_char__ {
    pub fn constructor_2(this: Ptr<Self>, mut mode: std__Ios_Openmode) {
        std_basic_streambuf_char__Tr_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_stringbuf_char__Tr__std_allocator_char__::__VTABLE_0,
        ));
        field!(this, mode_).write(mode);
        field!(this, buffer_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        CxxVector::construct(field_ptr!(this, data_), ());
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        text: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
        mut mode: std__Ios_Openmode,
    ) {
        let text = text.const_cast();
        std_basic_streambuf_char__Tr_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_stringbuf_char__Tr__std_allocator_char__::__VTABLE_0,
        ));
        field!(this, mode_).write(mode);
        field!(this, buffer_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        CxxVector::construct(field_ptr!(this, data_), ());
        {
            std_basic_string_char__Tr__std_allocator_char__::get_allocator(
                LvalueRef::bind((text).clone()),
                field_ptr!(this, allocator_),
            )
        };
        {
            std_basic_stringbuf_char__Tr__std_allocator_char__::__set(
                LvalueRef::bind(this.clone()),
                {
                    std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                        (text).clone(),
                    ))
                },
                {
                    std_basic_string_char__Tr__std_allocator_char__::size(LvalueRef::bind(
                        (text).clone(),
                    ))
                },
            )
        };
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if !({
            std_basic_stringbuf_char__Tr__std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        }) {
            return ({ char_traits_eof_71() }) as i32;
        }
        ({
            std_basic_stringbuf_char__Tr__std_allocator_char__::__update(LvalueRef::bind(
                this.clone(),
            ))
        });
        if ({ std_basic_streambuf_char__Tr_::gptr(LvalueRef::bind(field_ptr!(this, __base))) })
            == ({ std_basic_streambuf_char__Tr_::egptr(LvalueRef::bind(field_ptr!(this, __base))) })
        {
            return ({ char_traits_eof_71() }) as i32;
        }
        return ({
            char_traits_to_int_type_171(LvalueRef::bind({
                std_basic_streambuf_char__Tr_::gptr(LvalueRef::bind(field_ptr!(this, __base)))
            }))
        }) as i32;
    }
    fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_pointer();
        if !({
            std_basic_stringbuf_char__Tr__std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        }) {
            return -1_i32 as isize;
        }
        ({
            std_basic_stringbuf_char__Tr__std_allocator_char__::__update(LvalueRef::bind(
                this.clone(),
            ))
        });
        return (({
            std_basic_streambuf_char__Tr_::egptr(LvalueRef::bind(field_ptr!(this, __base)))
        }) - ({
            std_basic_streambuf_char__Tr_::gptr(LvalueRef::bind(field_ptr!(this, __base)))
        })) as i64 as isize;
    }
    fn pbackfail(this: LvalueRef<Self>, c: i32) -> i32 {
        let this = this.as_pointer();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        if ({ std_basic_streambuf_char__Tr_::eback(LvalueRef::bind(field_ptr!(this, __base))) })
            == ({ std_basic_streambuf_char__Tr_::gptr(LvalueRef::bind(field_ptr!(this, __base))) })
        {
            return ({ char_traits_eof_71() }) as i32;
        }
        if {
            temporary!(__tmp_114: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_114 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32)));
                char_traits_eq_int_type_72(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_114.as_pointer()),
                )
            }
        } {
            {
                std_basic_streambuf_char__Tr_::gbump(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    -1_i32,
                )
            };
            return ({ char_traits_not_eof_220(LvalueRef::bind(c.as_pointer())) }) as i32;
        }
        let mut same: bool = {
            Tr::eq(
                ({ char_traits_to_char_type_73(LvalueRef::bind(c.as_pointer())) }) as i8,
                elem!(
                    {
                        std_basic_streambuf_char__Tr_::gptr(LvalueRef::bind(field_ptr!(
                            this, __base
                        )))
                    },
                    -1_i32
                )
                .read(),
            )
        };
        if (!(same))
            && (!({
                std_basic_stringbuf_char__Tr__std_allocator_char__::__has(
                    LvalueRef::bind(this.clone()),
                    16 as std__Ios_Openmode,
                )
            }))
        {
            return ({ char_traits_eof_71() }) as i32;
        }
        ({
            std_basic_streambuf_char__Tr_::gbump(LvalueRef::bind(field_ptr!(this, __base)), -1_i32)
        });
        if !(same) {
            let __rhs = ({ char_traits_to_char_type_73(LvalueRef::bind(c.as_pointer())) }) as i8;
            ({ std_basic_streambuf_char__Tr_::gptr(LvalueRef::bind(field_ptr!(this, __base))) })
                .write(__rhs);
        }
        return *c.borrow();
    }
    fn overflow(this: LvalueRef<Self>, c: i32) -> i32 {
        let this = this.as_pointer();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        if !({
            std_basic_stringbuf_char__Tr__std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                16 as std__Ios_Openmode,
            )
        }) {
            return ({ char_traits_eof_71() }) as i32;
        }
        if {
            temporary!(__tmp_115: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_115 = Rc::new(RefCell::new(({ char_traits_eof_71() }) as i32)));
                char_traits_eq_int_type_72(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_115.as_pointer()),
                )
            }
        } {
            return ({ char_traits_not_eof_220(LvalueRef::bind(c.as_pointer())) }) as i32;
        }
        let mut grows: bool =
            ({ std_basic_streambuf_char__Tr_::pptr(LvalueRef::bind(field_ptr!(this, __base))) })
                == ({
                    std_basic_streambuf_char__Tr_::epptr(LvalueRef::bind(field_ptr!(this, __base)))
                });
        if grows {
            {
                std_basic_stringbuf_char__Tr__std_allocator_char__::__update(LvalueRef::bind(
                    this.clone(),
                ))
            };
            let mut read: usize = {
                std_basic_stringbuf_char__Tr__std_allocator_char__::__offset(
                    {
                        std_basic_streambuf_char__Tr_::eback(LvalueRef::bind(field_ptr!(
                            this, __base
                        )))
                    },
                    {
                        std_basic_streambuf_char__Tr_::gptr(LvalueRef::bind(field_ptr!(
                            this, __base
                        )))
                    },
                )
            };
            let mut written: usize = {
                std_basic_stringbuf_char__Tr__std_allocator_char__::__offset(
                    {
                        std_basic_streambuf_char__Tr_::pbase(LvalueRef::bind(field_ptr!(
                            this, __base
                        )))
                    },
                    {
                        std_basic_streambuf_char__Tr_::pptr(LvalueRef::bind(field_ptr!(
                            this, __base
                        )))
                    },
                )
            };
            if !((field!(this, buffer_).cloned()).is_null()) {
                CxxVector::assign_iterators(
                    (field_ptr!(this, data_)).bind_lvalue(),
                    ((Rc::new(RefCell::new(field!(this, buffer_).cloned()))).as_pointer())
                        .bind_parameter_object(),
                    ((Rc::new(RefCell::new(
                        field!(this, buffer_)
                            .cloned()
                            .offset((field!(this, size_).read()) as isize),
                    )))
                    .as_pointer())
                    .bind_parameter_object(),
                );
                field!(this, buffer_).write(Ptr::<i8>::null());
            }
            CxxVector::resize((field_ptr!(this, data_)).bind_lvalue(), {
                if ((*this.upgrade().deref()).data_).size() < 256_usize {
                    512_usize
                } else {
                    (2_usize).wrapping_mul(((*this.upgrade().deref()).data_).size())
                }
            });
            {
                std_basic_stringbuf_char__Tr__std_allocator_char__::__set_pointers(
                    LvalueRef::bind(this.clone()),
                    read,
                    written,
                )
            };
        }
        let __rhs = ({ char_traits_to_char_type_73(LvalueRef::bind(c.as_pointer())) }) as i8;
        ({ std_basic_streambuf_char__Tr_::pptr(LvalueRef::bind(field_ptr!(this, __base))) })
            .write(__rhs);
        {
            std_basic_streambuf_char__Tr_::pbump(LvalueRef::bind(field_ptr!(this, __base)), 1)
        };
        if grows {
            {
                std_basic_stringbuf_char__Tr__std_allocator_char__::__update(LvalueRef::bind(
                    this.clone(),
                ))
            };
        }
        return *c.borrow();
    }
    fn setbuf(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: isize,
    ) -> Ptr<std_basic_streambuf_char__Tr_> {
        let this = this.as_pointer();
        if (!((chars).is_null())) && (n >= 0_isize) {
            field!(this, buffer_).write((chars).clone());
            field!(this, size_).write(n as usize);
            {
                std_basic_stringbuf_char__Tr__std_allocator_char__::__set_pointers(
                    LvalueRef::bind(this.clone()),
                    0_usize,
                    0_usize,
                )
            };
        }
        return field_ptr!(this, __base);
    }
    fn seekoff(
        this: LvalueRef<Self>,
        mut offset: i64,
        mut from: std__Ios_Seekdir,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        let mut reads: bool = {
            std_basic_stringbuf_char__Tr__std_allocator_char__::__is(which, 8 as std__Ios_Openmode)
        };
        let mut writes: bool = {
            std_basic_stringbuf_char__Tr__std_allocator_char__::__is(which, 16 as std__Ios_Openmode)
        };
        if ((!(reads)) && (!(writes)))
            || ((reads)
                && (!({
                    std_basic_stringbuf_char__Tr__std_allocator_char__::__has(
                        LvalueRef::bind(this.clone()),
                        8 as std__Ios_Openmode,
                    )
                })))
            || ((writes)
                && (!({
                    std_basic_stringbuf_char__Tr__std_allocator_char__::__has(
                        LvalueRef::bind(this.clone()),
                        16 as std__Ios_Openmode,
                    )
                })))
            || ((reads) && (writes) && ((from as i32) == ((1 as std__Ios_Seekdir) as i32)))
        {
            return {
                let __v: Value<std_fpos___mbstate_t_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        ({
            std_basic_stringbuf_char__Tr__std_allocator_char__::__update(LvalueRef::bind(
                this.clone(),
            ))
        });
        let mut base: i64 = 0_i64;
        if (from as i32) == ((2 as std__Ios_Seekdir) as i32) {
            base = field!(this, size_).read() as i64;
        } else if (from as i32) == ((1 as std__Ios_Seekdir) as i32) {
            base = if reads {
                (({
                    std_basic_streambuf_char__Tr_::gptr(LvalueRef::bind(field_ptr!(this, __base)))
                }) - ({
                    std_basic_streambuf_char__Tr_::eback(LvalueRef::bind(field_ptr!(this, __base)))
                })) as i64
            } else {
                (({
                    std_basic_streambuf_char__Tr_::pptr(LvalueRef::bind(field_ptr!(this, __base)))
                }) - ({
                    std_basic_streambuf_char__Tr_::pbase(LvalueRef::bind(field_ptr!(this, __base)))
                })) as i64
            };
        }
        let mut target: i64 = base + offset;
        if (target < 0_i64) || (target > (field!(this, size_).read() as i64)) {
            return {
                let __v: Value<std_fpos___mbstate_t_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        let mut read: usize = {
            std_basic_stringbuf_char__Tr__std_allocator_char__::__offset(
                { std_basic_streambuf_char__Tr_::eback(LvalueRef::bind(field_ptr!(this, __base))) },
                { std_basic_streambuf_char__Tr_::gptr(LvalueRef::bind(field_ptr!(this, __base))) },
            )
        };
        let mut written: usize = {
            std_basic_stringbuf_char__Tr__std_allocator_char__::__offset(
                { std_basic_streambuf_char__Tr_::pbase(LvalueRef::bind(field_ptr!(this, __base))) },
                { std_basic_streambuf_char__Tr_::pptr(LvalueRef::bind(field_ptr!(this, __base))) },
            )
        };
        {
            std_basic_stringbuf_char__Tr__std_allocator_char__::__set_pointers(
                LvalueRef::bind(this.clone()),
                if reads { target as usize } else { read },
                if writes { target as usize } else { written },
            )
        };
        return {
            let __v: Value<std_fpos___mbstate_t_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), target);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn seekpos(
        this: LvalueRef<Self>,
        position: std_fpos___mbstate_t_,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        let position: Value<std_fpos___mbstate_t_> = Rc::new(RefCell::new(position));
        return {
            std_basic_stringbuf_char__Tr__std_allocator_char__::seekoff_virtual(
                LvalueRef::bind(this.clone()),
                { std_fpos___mbstate_t_::to_i64(LvalueRef::bind(position.as_pointer())) },
                0 as std__Ios_Seekdir,
                which,
            )
        };
    }
    fn __is(mut mode: std__Ios_Openmode, mut bit: std__Ios_Openmode) -> bool {
        return (({ operator_bitand_133(mode, bit) }) as i32)
            != (((0) as std__Ios_Openmode) as i32);
    }
    fn __has(this: LvalueRef<Const<Self>>, mut bit: std__Ios_Openmode) -> bool {
        let this = this.const_cast();
        return {
            std_basic_stringbuf_char__Tr__std_allocator_char__::__is(
                field!(this, mode_).read(),
                bit,
            )
        };
    }
    fn __offset(mut begin: Ptr<i8>, mut next: Ptr<i8>) -> usize {
        return ((next - begin) as i64) as usize;
    }
    fn __end(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut written: usize = {
            std_basic_stringbuf_char__Tr__std_allocator_char__::__offset(
                { std_basic_streambuf_char__Tr_::pbase(LvalueRef::bind(field_ptr!(this, __base))) },
                { std_basic_streambuf_char__Tr_::pptr(LvalueRef::bind(field_ptr!(this, __base))) },
            )
        };
        return if written > field!(this, size_).read() {
            written
        } else {
            field!(this, size_).read()
        };
    }
    fn __update(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut end: usize = {
            std_basic_stringbuf_char__Tr__std_allocator_char__::__end(LvalueRef::bind(this.clone()))
        };
        if end != field!(this, size_).read() {
            field!(this, size_).write(end);
        }
        if {
            std_basic_stringbuf_char__Tr__std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        } {
            let mut read: usize = {
                std_basic_stringbuf_char__Tr__std_allocator_char__::__offset(
                    {
                        std_basic_streambuf_char__Tr_::eback(LvalueRef::bind(field_ptr!(
                            this, __base
                        )))
                    },
                    {
                        std_basic_streambuf_char__Tr_::gptr(LvalueRef::bind(field_ptr!(
                            this, __base
                        )))
                    },
                )
            };
            let mut data: Ptr<i8> = {
                std_basic_stringbuf_char__Tr__std_allocator_char__::__data_23(LvalueRef::bind(
                    this.clone(),
                ))
            };
            {
                std_basic_streambuf_char__Tr_::setg(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    (data).clone(),
                    data.offset((read) as isize),
                    data.offset((field!(this, size_).read()) as isize),
                )
            };
        }
    }
    fn __data_23(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return if !((field!(this, buffer_).cloned()).is_null()) {
            field!(this, buffer_).cloned()
        } else {
            { ((*this.upgrade().deref()).data_).data() }
        };
    }
    fn __set_pointers(this: LvalueRef<Self>, mut read: usize, mut written: usize) {
        let this = this.as_pointer();
        let mut data: Ptr<i8> = {
            std_basic_stringbuf_char__Tr__std_allocator_char__::__data_23(LvalueRef::bind(
                this.clone(),
            ))
        };
        if {
            std_basic_stringbuf_char__Tr__std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        } {
            {
                std_basic_streambuf_char__Tr_::setg(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    (data).clone(),
                    data.offset((read) as isize),
                    data.offset((field!(this, size_).read()) as isize),
                )
            };
        }
        if {
            std_basic_stringbuf_char__Tr__std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                16 as std__Ios_Openmode,
            )
        } {
            {
                std_basic_streambuf_char__Tr_::setp(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    (data).clone(),
                    {
                        data.offset(
                            (if !((field!(this, buffer_).cloned()).is_null()) {
                                field!(this, size_).read()
                            } else {
                                ((*this.upgrade().deref()).data_).size()
                            }) as isize,
                        )
                    },
                )
            };
            'loop_: while written > 0_usize {
                let mut count: i32 = if written > ((1 << 30) as usize) {
                    1 << 30
                } else {
                    written as i32
                };
                {
                    std_basic_streambuf_char__Tr_::pbump(
                        LvalueRef::bind(field_ptr!(this, __base)),
                        count,
                    )
                };
                written = { (written).wrapping_sub(count as usize) };
            }
        }
    }
    fn __set(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: usize) {
        let this = this.as_pointer();
        object!(data, CxxVector<i8>, |data| CxxVector::construct(
            data.clone(),
            (if n < 1_usize { 1_usize } else { n },)
        ));
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    ({ (*data.borrow()).element(i) }).write(elem!(chars, i).read());
                }
                i.prefix_inc();
            }
        }
        Swappable::swap(
            (field_ptr!(this, data_)).bind_lvalue(),
            (data.as_pointer()).bind_lvalue(),
        );
        field!(this, buffer_).write(Ptr::<i8>::null());
        field!(this, size_).write(n);
        {
            std_basic_stringbuf_char__Tr__std_allocator_char__::__set_pointers(
                LvalueRef::bind(this.clone()),
                0_usize,
                if {
                    std_basic_stringbuf_char__Tr__std_allocator_char__::__is(
                        field!(this, mode_).read(),
                        { operator_bitor_134(2 as std__Ios_Openmode, 1 as std__Ios_Openmode) },
                    )
                } {
                    n
                } else {
                    0_usize
                },
            )
        };
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(320)]
pub struct std_basic_istringstream_char__Tr__std_allocator_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__Tr_>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__Tr_>,
    #[offset(96)]
    #[byte_size(104)]
    pub __base: std_basic_istream_char__Tr_,
    #[offset(200)]
    #[byte_size(120)]
    buffer_: std_basic_stringbuf_char__Tr__std_allocator_char__,
}
impl std_basic_istringstream_char__Tr__std_allocator_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_istringstream_char__Tr__std_allocator_char__>(
            c"NSt7__cxx1119basic_istringstreamIc2TrSaIcEEE",
        ),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__Tr_>::owner::<
                std_basic_istringstream_char__Tr__std_allocator_char__,
            >(&(__this).derived_ptr::<std_basic_ios_char__Tr_>(
                offset_of_field!(std_basic_ios_char__Tr_, __base),
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_istringstream_char__Tr__std_allocator_char__>(
                )
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__Tr_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__Tr_>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__Tr_,
                    std_basic_istringstream_char__Tr__std_allocator_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__Tr_>::owner::<
                std_basic_istringstream_char__Tr__std_allocator_char__,
            >(&(__this).derived_ptr::<std_basic_ios_char__Tr_>(
                offset_of_field!(std_basic_ios_char__Tr_, __base),
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__Tr_>::owner::<
                std_basic_istringstream_char__Tr__std_allocator_char__,
            >(&(__this).derived_ptr::<std_basic_ios_char__Tr_>(
                offset_of_field!(std_basic_ios_char__Tr_, __base),
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_istringstream_char__Tr__std_allocator_char__ {
    fn delete_virtual(__p: Ptr<std_basic_istringstream_char__Tr__std_allocator_char__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_istringstream_char__Tr__std_allocator_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_istringstream_char__Tr__std_allocator_char__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_istringstream_char__Tr__std_allocator_char__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        text: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
        mut mode: std__Ios_Openmode,
    ) {
        Self::constructor_3_base(this, true, text, mode)
    }
    pub fn constructor_3_base(
        this: Ptr<Self>,
        __complete: bool,
        text: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
        mut mode: std__Ios_Openmode,
    ) {
        let text = text.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__Tr_::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_istream_char__Tr_::constructor_2_base(field_ptr!(this, __base), false);
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istringstream_char__Tr__std_allocator_char__::__VTABLE_0,
        ));
        std_basic_stringbuf_char__Tr__std_allocator_char__::constructor_3(
            field_ptr!(this, buffer_),
            LvalueRef::bind((text).clone()),
            { operator_bitor_134(mode, 8 as std__Ios_Openmode) },
        );
        {
            std_basic_ios_char__Tr_::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                field_ptr!(field_ptr!(this, buffer_), __base),
            )
        };
    }
}
impl Destructible for std_basic_istringstream_char__Tr__std_allocator_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istringstream_char__Tr__std_allocator_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, buffer_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(312)]
pub struct std_basic_ostringstream_char__Tr__std_allocator_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__Tr_>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__Tr_>,
    #[offset(96)]
    #[byte_size(96)]
    pub __base: std_basic_ostream_char__Tr_,
    #[offset(192)]
    #[byte_size(120)]
    buffer_: std_basic_stringbuf_char__Tr__std_allocator_char__,
}
impl std_basic_ostringstream_char__Tr__std_allocator_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ostringstream_char__Tr__std_allocator_char__>(
            c"NSt7__cxx1119basic_ostringstreamIc2TrSaIcEEE",
        ),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__Tr_>::owner::<
                std_basic_ostringstream_char__Tr__std_allocator_char__,
            >(&(__this).derived_ptr::<std_basic_ios_char__Tr_>(
                offset_of_field!(std_basic_ios_char__Tr_, __base),
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ostringstream_char__Tr__std_allocator_char__>(
                )
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__Tr_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__Tr_>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__Tr_,
                    std_basic_ostringstream_char__Tr__std_allocator_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__Tr_>::owner::<
                std_basic_ostringstream_char__Tr__std_allocator_char__,
            >(&(__this).derived_ptr::<std_basic_ios_char__Tr_>(
                offset_of_field!(std_basic_ios_char__Tr_, __base),
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__Tr_>::owner::<
                std_basic_ostringstream_char__Tr__std_allocator_char__,
            >(&(__this).derived_ptr::<std_basic_ios_char__Tr_>(
                offset_of_field!(std_basic_ios_char__Tr_, __base),
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ostringstream_char__Tr__std_allocator_char__ {
    fn delete_virtual(__p: Ptr<std_basic_ostringstream_char__Tr__std_allocator_char__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ostringstream_char__Tr__std_allocator_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_ostringstream_char__Tr__std_allocator_char__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostringstream_char__Tr__std_allocator_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__Tr_::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_ostream_char__Tr_::constructor_2_base(field_ptr!(this, __base), false);
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostringstream_char__Tr__std_allocator_char__::__VTABLE_0,
        ));
        std_basic_stringbuf_char__Tr__std_allocator_char__::constructor_2(
            field_ptr!(this, buffer_),
            16 as std__Ios_Openmode,
        );
        {
            std_basic_ios_char__Tr_::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                field_ptr!(field_ptr!(this, buffer_), __base),
            )
        };
    }
}
impl Destructible for std_basic_ostringstream_char__Tr__std_allocator_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostringstream_char__Tr__std_allocator_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, buffer_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_stack_int__std_deque_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(40)]
    c: std_deque_int__std_allocator_int__,
}
impl std_stack_int__std_deque_int__std_allocator_int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_deque_int__std_allocator_int__::constructor_1(field_ptr!(this, c));
    }
    pub fn __container(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_deque_int__std_allocator_int__>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, c));
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_stack_int__std_deque_int__std_allocator_int___>>,
    ) {
        let _a0 = _a0.const_cast();
        std_deque_int__std_allocator_int__::constructor_7(
            field_ptr!(this, c),
            LvalueRef::bind(field_ptr!(_a0, c)),
        );
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        _a0: RvalueRef<std_stack_int__std_deque_int__std_allocator_int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std_deque_int__std_allocator_int__::constructor_9(
            field_ptr!(this, c),
            RvalueRef::bind(field_ptr!(_a0, c)),
        );
    }
}
pub fn operator_lt_221(
    a: LvalueRef<Const<std_stack_int__std_deque_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_stack_int__std_deque_int__std_allocator_int___>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_lt_41(
            LvalueRef::bind(
                ({
                    std_stack_int__std_deque_int__std_allocator_int___::__container(
                        LvalueRef::bind((a).clone()),
                    )
                })
                .const_cast(),
            ),
            LvalueRef::bind(
                ({
                    std_stack_int__std_deque_int__std_allocator_int___::__container(
                        LvalueRef::bind((b).clone()),
                    )
                })
                .const_cast(),
            ),
        )
    };
}
pub fn operator_ge_222(
    a: LvalueRef<Const<std_stack_int__std_deque_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_stack_int__std_deque_int__std_allocator_int___>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_ge_43(
            LvalueRef::bind(
                ({
                    std_stack_int__std_deque_int__std_allocator_int___::__container(
                        LvalueRef::bind((a).clone()),
                    )
                })
                .const_cast(),
            ),
            LvalueRef::bind(
                ({
                    std_stack_int__std_deque_int__std_allocator_int___::__container(
                        LvalueRef::bind((b).clone()),
                    )
                })
                .const_cast(),
            ),
        )
    };
}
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
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(field_ptr!(this, value), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args_0: RvalueRef<i32>, args_1: RvalueRef<i32>) {
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((
            Rc::new(RefCell::new(args_0.read())),
            Rc::new(RefCell::new(args_1.read())),
        ));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i64>, Value<i64>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(field_ptr!(this, value), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_5(this: Ptr<Self>, args: LvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_2_4(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let key = key.as_pointer();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.read());
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(args.read());
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_node_std_pair_const_int__int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
pub fn __cpp2rust_next_bucket_count_223(mut n: usize) -> usize {
    if n < 14_usize {
        return ({
            let __idx0 = (n) as usize;
            small_224.with(|rc| rc.borrow()[__idx0])
        }) as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while count > 0_usize {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_225.with(|rc| rc.borrow()[__idx0])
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
            primes_225.with(|rc| rc.borrow()[__idx0])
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub fn operator_eq_226(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_227(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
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
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_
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
    hash_: std_hash_int_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_int_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_18 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_42 ( this: LvalueRef<Self> , value: RvalueRef<(Value<i32>, Value<i32>) >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let value = value.as_pointer(); { return   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__insert_node ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }   ;
} panic!("ub: non-void function does not return a value") } pub fn insert_45 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , value: RvalueRef<(Value<i32>, Value<i32>) >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let value = value.as_pointer(); { return   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__insert_hint ( LvalueRef::bind(this.clone()) , hint ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }   ;
} panic!("ub: non-void function does not return a value") } pub fn extract_55 ( this: LvalueRef<Self> , __return: Ptr< std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let position : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::find_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   )) ;
;
;
if { temporary!(__tmp_116: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_116 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::end_24 ( LvalueRef::bind(this.clone()) , ) }   ))); operator_eq_226 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_116.as_pointer() ) , ) }   } { __return .write ( <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() ) ;
return ;
;
} std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_2(__return.clone(),   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__detach ( LvalueRef::bind(this.clone()) , { (*position.borrow()) . __link_ .clone() } , ) }   , LvalueRef::bind(field_ptr!(this , allocator_) )) ;
return ;
;
} pub fn insert_57 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , node: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let node = node.as_pointer(); { return if   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::empty ( LvalueRef::bind((node ).clone()) , ) }   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::end_24 ( LvalueRef::bind(this.clone()) , ) }   } else {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__insert_hint ( LvalueRef::bind(this.clone()) , hint ,   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::__release ( LvalueRef::bind((node ).clone()) , ) }   , ) }   } ;
} panic!("ub: non-void function does not return a value") } pub fn find_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__find_91_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,  key.read()  , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.as_pointer(); let mut bucket : usize =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > =   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ;
;
;
'loop_: while  { field!(previous , next).cloned()  } != { (link ).clone() }  { previous = field!(previous , next).cloned() ;
} let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut next_bucket : usize = if ! ( ( next ).is_null() ) {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , (next ).clone() , ) }   } else { bucket } ;
;
;
if   next_bucket != bucket   { elem!(field!(this , buckets_).cloned() , next_bucket ) .write( (previous ).clone() ) ;
} if (  { (previous ).clone() } == {   elem!(field!(this , buckets_).cloned() , bucket ) .read()    }  ) && (   ( ( next ).is_null() ) || (   next_bucket != bucket   )   ) { elem!(field!(this , buckets_).cloned() , bucket ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} field!(previous , next) .write( (next ).clone() ) ;
field!(link , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_117: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_117 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_227 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_117.as_pointer() ) , ) }   } { 'for_body: {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__insert_node ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   ;
} std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_223 ( n , ) }   ;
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
} ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { let mut after : bool = ( ! ( true ) ) && (   field!(this , size_).read() <= 20_usize   ) ;
;
;
let key : Ptr< i32 > = (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ;
;
;
'loop_: while ( ! ( ( hint ).is_null() ) ) && ( ! (   { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__key ( (hint ).clone() , ) }   ).const_cast() ) , ) }   ) ) { hint = if after { field!(hint , next).cloned() } else { Ptr::<std___cpp2rust_hash_link>::null() } ;
} ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > = if ! ( ( hint ).is_null() ) { (hint ).clone() } else {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__before ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , code , ) }   } ;
;
;
if ( previous ).is_null() {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , bucket , ) }   ;
} else { if ( after ) && ( ( hint ).is_null() ) { previous = field!(previous , next).cloned() ;
} field!(field!(node , __base), next) .write( field!(previous , next).cloned() ) ;
field!(previous , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
if ( ! ( ( field!(field!(node , __base), next).cloned() ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , field!(field!(node , __base), next).cloned() , ) }    } != { bucket  }  ) { elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , field!(field!(node , __base), next).cloned() , ) }   ) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
} } } field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __before ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > =   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ;
;
;
if ( previous ).is_null() { return Ptr::<std___cpp2rust_hash_link>::null() ;
} 'loop_: while ( ! ( ( field!(previous , next).cloned() ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , field!(previous , next).cloned() , ) }    } == { bucket  }  ) { if (  { field!((field!(previous , next).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , code).read()  } == { code  }  ) && (   { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__key ( field!(previous , next).cloned() , ) }   ).const_cast() ) , ) }   ) { return previous ;
} previous = field!(previous , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_link>::null() ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( (link ).clone() ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut code : usize =   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,  (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast().read()  , ) }   ;
;
;
{ return   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__attach ( LvalueRef::bind(this.clone()) , node , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }   ;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { let mut code : usize =   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,  (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast().read()  , ) }   ;
;
;
return   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__attach ( LvalueRef::bind(this.clone()) , node , code , (hint . __link_ ).clone() , ) }   ;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
if ( ! ( false ) ) && ( ! ( ( previous ).is_null() ) ) && (   previous_bucket == bucket   ) { field!(link , next) .write( field!(previous , next).cloned() ) ;
field!(previous , next) .write( (link ).clone() ) ;
if ( ! ( ( field!(link , next).cloned() ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }    } != { bucket  }  ) { elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( (link ).clone() ) ;
} } else {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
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
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__new_77_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} pub fn emplace_hint_50_int_int ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__insert_hint ( LvalueRef::bind(this.clone()) , hint ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__new_77_int_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) }   , ) }   ;
} fn __new_77_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __find_91_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_33 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_30 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_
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
    hash_: std_hash_int_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_int_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_18 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_42 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > , value: RvalueRef<(Value<i32>, Value<i32>) >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut code : usize =   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,  (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast().read()  , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_91_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_45 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , value: RvalueRef<(Value<i32>, Value<i32>) >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let value = value.as_pointer(); { return { temporary!(__tmp_118: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_118,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::insert_42 ( LvalueRef::bind(this.clone()) , __tmp_118.as_pointer() , RvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_119: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_119 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_227 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_119.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_223 ( n , ) }   ;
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
} ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( (link ).clone() ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,  (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast().read()  , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_91_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_120: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_120,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_120.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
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
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} pub fn insert_46_struct_std_pair_long__long__0 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , value: RvalueRef<(Value<i64>, Value<i64>) >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let value = value.as_pointer(); return   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , hint ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_long__long_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }   ;
} fn __new_77_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_long__long_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i64>, Value<i64>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std___cpp2rust_mapped_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return   { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) }   ;
} fn __new_77_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __find_91_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_33 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_30 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_224: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_225: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
pub struct std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ , }
impl std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_121: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_122: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_123: Value<CxxAllocator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_121 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_122 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_123 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_9_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > , key: RvalueRef<i32 >, args: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer(); let mut code : usize =   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) ,  key.read()  , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_91_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( { temporary!(__tmp_124: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) ,   { temporary!(__tmp_124 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std___cpp2rust_mapped_int_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_124.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} pub fn insert_or_assign_10_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > , key: RvalueRef<i32 >, value: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let value = value.as_pointer(); let mut code : usize =   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) ,  key.read()  , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_91_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { (*((*node .upgrade().deref()) . value ).1.borrow_mut()) =  value.read()  ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_77_int_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} pub fn try_emplace_12_int ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , key: RvalueRef<i32 >, args: RvalueRef<i32 >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer(); return { temporary!(__tmp_125: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_125,   { std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::try_emplace_9_int ( LvalueRef::bind(this.clone()) , __tmp_125.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} pub fn insert_or_assign_14_int ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , key: RvalueRef<i32 >, value: RvalueRef<i32 >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.as_pointer(); let value = value.as_pointer(); return { temporary!(__tmp_126: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_126,   { std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::insert_or_assign_10_int ( LvalueRef::bind(this.clone()) , __tmp_126.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ , }
impl std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_127: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_128: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_129: Value<CxxAllocator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_127 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_128 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_129 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Tr {}
impl Tr {
    pub fn eq(mut a: i8, mut b: i8) -> bool {
        return ((a as i32) | 32) == ((b as i32) | 32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Al_char_ {}
impl Al_char_ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        return {
            temporary!(__tmp_130: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<i8> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_130 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                n,
            )
        };
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i8>, mut n: usize) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_131: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<i8> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_131 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                (p).clone(),
                n,
            )
        };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, std_basic_string_char__Tr__std_allocator_char__, |a| {
        temporary!(__tmp_132: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_basic_string_char__Tr__std_allocator_char__::constructor_10(
            a.clone(),
            Ptr::<i8>::from_string_literal(b"abc"),
            LvalueRef::bind(temporary!(
                __tmp_132 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    object!(b, std_basic_string_char__Tr__std_allocator_char__, |b| {
        temporary!(__tmp_133: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_basic_string_char__Tr__std_allocator_char__::constructor_10(
            b.clone(),
            Ptr::<i8>::from_string_literal(b"x"),
            LvalueRef::bind(temporary!(
                __tmp_133 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    std_basic_string_char__Tr__std_allocator_char__::operator_add_assign_65(
        LvalueRef::bind(a.as_pointer()),
        LvalueRef::bind(b.as_pointer()),
    );
    {
        std_basic_string_char__Tr__std_allocator_char__::insert_83(
            LvalueRef::bind(a.as_pointer()),
            0_usize,
            Ptr::<i8>::from_string_literal(b"zz"),
        )
    };
    {
        std_basic_string_char__Tr__std_allocator_char__::insert_87_char_ptr_0(
            LvalueRef::bind(a.as_pointer()),
            {
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    a.as_pointer(),
                ))
            },
            'c' as i8,
        )
    };
    {
        std_basic_string_char__Tr__std_allocator_char__::insert_86(
            LvalueRef::bind(a.as_pointer()),
            0_usize,
            1_usize,
            'c' as i8,
        )
    };
    {
        std_basic_string_char__Tr__std_allocator_char__::erase(
            LvalueRef::bind(a.as_pointer()),
            0_usize,
            1_usize,
        )
    };
    {
        std_basic_string_char__Tr__std_allocator_char__::erase_94_char_ptr_0(
            LvalueRef::bind(a.as_pointer()),
            {
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    a.as_pointer(),
                ))
            },
        )
    };
    {
        std_basic_string_char__Tr__std_allocator_char__::replace_97(
            LvalueRef::bind(a.as_pointer()),
            0_usize,
            1_usize,
            Ptr::<i8>::from_string_literal(b"b"),
        )
    };
    {
        std_basic_string_char__Tr__std_allocator_char__::replace_103_char_ptr_char_ptr_0_0(
            LvalueRef::bind(a.as_pointer()),
            {
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    a.as_pointer(),
                ))
            },
            {
                std_basic_string_char__Tr__std_allocator_char__::end_26(LvalueRef::bind(
                    a.as_pointer(),
                ))
            },
            Ptr::<i8>::from_string_literal(b"q"),
        )
    };
    {
        std_basic_string_char__Tr__std_allocator_char__::replace_104_char_ptr_char_ptr_0_0(
            LvalueRef::bind(a.as_pointer()),
            {
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    a.as_pointer(),
                ))
            },
            ({
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    a.as_pointer(),
                ))
            })
            .offset((1) as isize),
            2_usize,
            'c' as i8,
        )
    };
    {
        std_basic_string_char__Tr__std_allocator_char__::insert_88_char_ptr_0(
            LvalueRef::bind(a.as_pointer()),
            {
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    a.as_pointer(),
                ))
            },
            2_usize,
            'd' as i8,
        )
    };
    {
        std_basic_string_char__Tr__std_allocator_char__::insert_89_char_ptr_char_ptr_0_void(
            LvalueRef::bind(a.as_pointer()),
            {
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    a.as_pointer(),
                ))
            },
            {
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    b.as_pointer(),
                ))
            },
            {
                std_basic_string_char__Tr__std_allocator_char__::end_26(LvalueRef::bind(
                    b.as_pointer(),
                ))
            },
        )
    };
    {
        temporary!(__tmp_135: Value<Box<[ i8 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_134: Value<CxxInitializerList<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = a.as_pointer();
            temporary!(
                __tmp_134 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(
                        __tmp_135 =
                            Rc::new(RefCell::new(Box::<[_]>::from(['1' as i8, '2' as i8,])))
                    )
                    .decay(),
                    2
                )))
            );
            std_basic_string_char__Tr__std_allocator_char__::insert_90_char_ptr_0(
                LvalueRef::bind(__object),
                {
                    std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                        a.as_pointer(),
                    ))
                },
                ParameterObject::bind(__tmp_134.as_pointer()),
            )
        }
    };
    object!(c, std_basic_string_char__Tr__std_allocator_char__, |c| {
        temporary!(__tmp_137: Value<std_basic_string_char__Tr__std_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_136: Value<std_basic_string_char__Tr__std_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_136, {
                temporary!(
                    __tmp_137,
                    operator_add_62(
                        __tmp_137.as_pointer(),
                        LvalueRef::bind(a.as_pointer()),
                        LvalueRef::bind(b.as_pointer()),
                    )
                );
                operator_add_65(
                    __tmp_136.as_pointer(),
                    RvalueRef::bind(__tmp_137.as_pointer()),
                    'c' as i8,
                )
            });
            operator_add_64(
                c.clone(),
                RvalueRef::bind(__tmp_136.as_pointer()),
                Ptr::<i8>::from_string_literal(b"d"),
            )
        }
    });
    {
        temporary!(__tmp_138: Value<std_basic_string_char__Tr__std_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_138,
                operator_add_63(
                    __tmp_138.as_pointer(),
                    'c' as i8,
                    LvalueRef::bind(c.as_pointer()),
                )
            );
            assign!(c = RvalueRef(__tmp_138))
        }
    };
    if ({
        operator_eq_66(
            LvalueRef::bind(a.as_pointer()),
            LvalueRef::bind(b.as_pointer()),
        )
    }) || ({
        operator_lt_67(
            LvalueRef::bind(a.as_pointer()),
            Ptr::<i8>::from_string_literal(b"x"),
        )
    }) {
        {
            std_basic_ostream_char__std_char_traits_char__::put(
                LvalueRef::bind(cout_199.with(|v| v.as_pointer())),
                'c' as i8,
            )
        };
    }
    object!(
        os,
        std_basic_ostringstream_char__Tr__std_allocator_char__::constructor_1()
    );
    operator_shl_68(
        LvalueRef::bind(field_ptr!(os.as_pointer(), __base)),
        LvalueRef::bind(a.as_pointer()),
    );
    object!(
        is,
        std_basic_istringstream_char__Tr__std_allocator_char__::constructor_3(
            LvalueRef::bind(a.as_pointer()),
            8 as std__Ios_Openmode
        )
    );
    operator_shr_69(
        LvalueRef::bind(field_ptr!(is.as_pointer(), __base)),
        LvalueRef::bind(b.as_pointer()),
    );
    {
        getline_78(
            LvalueRef::bind(field_ptr!(is.as_pointer(), __base)),
            LvalueRef::bind(b.as_pointer()),
        )
    };
    object!(
        x,
        std_basic_string_char__std_char_traits_char___Al_char__,
        |x| {
            temporary!(__tmp_139: Value<Al_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char__std_char_traits_char___Al_char__::constructor_10(
                x.clone(),
                Ptr::<i8>::from_string_literal(b"abc"),
                LvalueRef::bind(temporary!(
                    __tmp_139 = Rc::new(RefCell::new(<Al_char_>::default()))
                )),
            )
        }
    );
    let y: Value<std_basic_string_char__std_char_traits_char___Al_char__> = Rc::new(RefCell::new(
        <std_basic_string_char__std_char_traits_char___Al_char__>::default(),
    ));
    let _dtor_y = DestroyGuard::new(&y);
    operator_shl_83(
        LvalueRef::bind(
            ({
                operator_shl_83(
                    LvalueRef::bind(cout_199.with(|v| v.as_pointer())),
                    LvalueRef::bind(x.as_pointer()),
                )
            })
            .as_pointer(),
        ),
        LvalueRef::bind(y.as_pointer()),
    );
    operator_shr_84(
        LvalueRef::bind((cin_201.with(Ptr::clone)).clone()),
        LvalueRef::bind(x.as_pointer()),
    );
    {
        getline_86(
            LvalueRef::bind((cin_201.with(Ptr::clone)).clone()),
            LvalueRef::bind(y.as_pointer()),
            ',' as i8,
        )
    };
    {
        temporary!(__tmp_140: Value<std_basic_string_char__std_char_traits_char___Al_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_140,
                operator_add_82(
                    __tmp_140.as_pointer(),
                    LvalueRef::bind(y.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"z"),
                )
            );
            assign!(x = RvalueRef(__tmp_140))
        }
    };
    object!(
        sh,
        std_basic_string_short__std_char_traits_short___std_allocator_short__::constructor_1()
    );
    {
        std_basic_string_short__std_char_traits_short___std_allocator_short__::push_back(
            LvalueRef::bind(sh.as_pointer()),
            3_i16,
        )
    };
    {
        std_basic_string_short__std_char_traits_short___std_allocator_short__::append_60(
            LvalueRef::bind(sh.as_pointer()),
            3_usize,
            4_i16,
        )
    };
    std_basic_string_short__std_char_traits_short___std_allocator_short__::operator_add_assign_65(
        LvalueRef::bind(sh.as_pointer()),
        LvalueRef::bind(sh.as_pointer()),
    );
    object!(uc, std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__::constructor_1());
    {
        std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__::push_back ( LvalueRef::bind(uc .as_pointer() ) , 3_u8 , )
    };
    object!(
        w,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        |w| {
            temporary!(__tmp_141: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(w.clone(), Ptr::<i32 >::from_string_literal(&[97 as i32 , 98 as i32 , 99 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_141 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        }
    );
    {
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_87_wchar_t_ptr_0 ( LvalueRef::bind(w .as_pointer() ) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(w .as_pointer() ) , ) }   ,   99 as i32   , )
    };
    {
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_86(
            LvalueRef::bind(w.as_pointer()),
            0_usize,
            2_usize,
            99 as i32,
        )
    };
    object!(
        u,
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        |u| {
            temporary!(__tmp_142: Value<CxxAllocator<u16> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_10(u.clone(), Ptr::<u16 >::from_string_literal(&[97 as u16 , 98 as u16 , 99 as u16 , 0 as u16 , ] ) , LvalueRef::bind(temporary!(__tmp_142 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        }
    );
    operator_shl_193(
        LvalueRef::bind(wcout_202.with(|v| v.as_pointer())),
        LvalueRef::bind(w.as_pointer()),
    );
    object!(
        m,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1()
    );
    {
        temporary!(__tmp_143: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(
                    __tmp_143 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new(1)),
                        Rc::new(RefCell::new(2))
                    )))
                );
                std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::insert_38 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_143.as_pointer() ) , )
            };
        }
    };
    {
        temporary!(__tmp_144: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_145: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = field_ptr!(m.as_pointer(), __base);
            temporary!(
                __tmp_144 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(1)),
                    Rc::new(RefCell::new(2))
                )))
            );
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::insert_41 ( LvalueRef::bind(__object) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_145 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_144.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_146: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_147: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_146 = Rc::new(RefCell::new(1)));
                temporary!(__tmp_147 = Rc::new(RefCell::new(2)));
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_10_int ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_146.as_pointer() ) , RvalueRef ::bind ( __tmp_147.as_pointer() ) , )
            };
        }
    };
    {
        temporary!(__tmp_148: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_149: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_150: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = m.as_pointer();
            temporary!(__tmp_148 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_149 = Rc::new(RefCell::new(2)));
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::try_emplace_14_int ( LvalueRef::bind(__object) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_150 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_148.as_pointer() ) , RvalueRef ::bind ( __tmp_149.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_151: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_152: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_153: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = m.as_pointer();
            temporary!(__tmp_151 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_152 = Rc::new(RefCell::new(2)));
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::insert_or_assign_16_int ( LvalueRef::bind(__object) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_153 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_151.as_pointer() ) , RvalueRef ::bind ( __tmp_152.as_pointer() ) , )
        }
    };
    object!(n,  std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  , |n| { temporary!(__tmp_154: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_154 = Rc::new(RefCell::new(1 ))); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::extract_51 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , n.clone() , LvalueRef ::bind ( __tmp_154.as_pointer() ) , ) }    });
    {
        temporary!(__tmp_155: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::insert_53 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_155 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( n .as_pointer() ) , )
        }
    };
    {
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::swap(
            LvalueRef::bind(m.as_pointer()),
            LvalueRef::bind(m.as_pointer()),
        )
    };
    object!(um, std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1());
    {
        temporary!(__tmp_156: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_156 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(1)),
                    Rc::new(RefCell::new(2))
                )))
            );
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::insert_42 ( LvalueRef::bind(field_ptr!(um .as_pointer() , __base) ) , RvalueRef ::bind ( __tmp_156.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_157: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_158: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = field_ptr!(um.as_pointer(), __base);
            temporary!(
                __tmp_157 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(1)),
                    Rc::new(RefCell::new(2))
                )))
            );
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::insert_45 ( LvalueRef::bind(__object) , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_158 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::begin_21 ( LvalueRef::bind(field_ptr!(um .as_pointer() , __base) ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_157.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_159: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_160: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_161: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = field_ptr!(um.as_pointer(), __base);
            temporary!(__tmp_159 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_160 = Rc::new(RefCell::new(2)));
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::emplace_hint_50_int_int ( LvalueRef::bind(__object) , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_161 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::begin_21 ( LvalueRef::bind(field_ptr!(um .as_pointer() , __base) ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_159.as_pointer() ) , RvalueRef ::bind ( __tmp_160.as_pointer() ) , )
        }
    };
    object!(un,  std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  , |un| { temporary!(__tmp_162: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_162 = Rc::new(RefCell::new(1 ))); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::extract_55 ( LvalueRef::bind(field_ptr!(um .as_pointer() , __base) ) , un.clone() , LvalueRef ::bind ( __tmp_162.as_pointer() ) , ) }    });
    {
        temporary!(__tmp_163: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::insert_57 ( LvalueRef::bind(field_ptr!(um .as_pointer() , __base) ) , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_163 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::begin_21 ( LvalueRef::bind(field_ptr!(um .as_pointer() , __base) ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( un .as_pointer() ) , )
        }
    };
    object!(uu, std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1());
    {
        temporary!(__tmp_164: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_165: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = field_ptr!(uu.as_pointer(), __base);
            temporary!(
                __tmp_164 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(1)),
                    Rc::new(RefCell::new(2))
                )))
            );
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::insert_45 ( LvalueRef::bind(__object) , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_165 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(field_ptr!(uu .as_pointer() , __base) ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_164.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_166: Value<(Value<i64>, Value<i64>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_167: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = field_ptr!(uu.as_pointer(), __base);
            temporary!(
                __tmp_166 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(1_i64)),
                    Rc::new(RefCell::new(2_i64))
                )))
            );
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::insert_46_struct_std_pair_long__long__0 ( LvalueRef::bind(__object) , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_167 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(field_ptr!(uu .as_pointer() , __base) ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_166.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_168: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_169: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_170: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = uu.as_pointer();
            temporary!(__tmp_168 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_169 = Rc::new(RefCell::new(2)));
            std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::try_emplace_12_int ( LvalueRef::bind(__object) , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_170 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(field_ptr!(uu .as_pointer() , __base) ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_168.as_pointer() ) , RvalueRef ::bind ( __tmp_169.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_171: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_172: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_173: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = uu.as_pointer();
            temporary!(__tmp_171 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_172 = Rc::new(RefCell::new(2)));
            std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::insert_or_assign_14_int ( LvalueRef::bind(__object) , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_173 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(field_ptr!(uu .as_pointer() , __base) ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_171.as_pointer() ) , RvalueRef ::bind ( __tmp_172.as_pointer() ) , )
        }
    };
    object!(l, std_list_int__std_allocator_int__::constructor_1());
    {
        std_list_int__std_allocator_int__::sort(LvalueRef::bind(l.as_pointer()))
    };
    object!(
        s1,
        std_stack_int__std_deque_int__std_allocator_int___::constructor_1()
    );
    object!(
        s2,
        std_stack_int__std_deque_int__std_allocator_int___::constructor_1()
    );
    let mut q: bool = ({
        operator_lt_221(
            LvalueRef::bind(s1.as_pointer()),
            LvalueRef::bind(s2.as_pointer()),
        )
    }) || ({
        operator_ge_222(
            LvalueRef::bind(s1.as_pointer()),
            LvalueRef::bind(s2.as_pointer()),
        )
    });
    object!(
        q1,
        std_queue_int__std_deque_int__std_allocator_int___::constructor_1()
    );
    object!(
        q2,
        std_queue_int__std_deque_int__std_allocator_int___::constructor_1()
    );
    q = ({
        operator_ne_218(
            LvalueRef::bind(q1.as_pointer()),
            LvalueRef::bind(q2.as_pointer()),
        )
    }) || ({
        operator_le_219(
            LvalueRef::bind(q1.as_pointer()),
            LvalueRef::bind(q2.as_pointer()),
        )
    });
    0
}
pub fn allocator_traits_allocate_90(allocator: LvalueRef<Al_char_>, mut size: usize) -> Ptr<i8> {
    let allocator = allocator.as_pointer();
    return { Al_char_::allocate(LvalueRef::bind((allocator).clone()), size) };
}
pub fn allocator_traits_deallocate_92(
    allocator: LvalueRef<Al_char_>,
    mut pointer: Ptr<i8>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    {
        Al_char_::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    };
}
pub fn __allocator_construct_228(mut _a0: i64, _a1: LvalueRef<Al_char_>, mut object: Ptr<i8>) {
    let _a1 = _a1.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i8>();
        (__p.clone()).write(0_i8);
        __p
    };
}
pub fn allocator_traits_construct_91(allocator: LvalueRef<Al_char_>, mut object: Ptr<i8>) {
    let allocator = allocator.as_pointer();
    {
        __allocator_construct_228(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    };
}
pub fn basic_string_operator_EqualEqual_111(mut a: Ptr<i8>, b: LvalueRef<Const<Vec<i8>>>) -> bool {
    let b = b.const_cast();
    return 0 == (*b.upgrade().deref()).compare_chars(&(a).to_c_bytes()) as i32;
}
pub fn char_traits_eq_57(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
pub fn char_traits_eq_60(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_eq_89(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_lt_80(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { ((a.read()) as u8) as i32 } < { ((b.read()) as u8) as i32 };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_copy_172(mut to: Ptr<i8>, mut from: Ptr<i8>, mut n: usize) -> Ptr<i8> {
    {
        let mut i: usize = 0_usize;
        'loop_: while i < n {
            'for_body: {
                elem!(to, i).write(elem!(from, i).read());
            }
            i.prefix_inc();
        }
    }
    return to;
}
pub fn char_traits_copy_174(mut to: Ptr<i32>, mut from: Ptr<i32>, mut n: usize) -> Ptr<i32> {
    {
        let mut i: usize = 0_usize;
        'loop_: while i < n {
            'for_body: {
                elem!(to, i).write(elem!(from, i).read());
            }
            i.prefix_inc();
        }
    }
    return to;
}
pub fn char_traits_eof_71() -> i32 {
    return -1_i32 as i32;
}
pub fn char_traits_eof_175() -> u32 {
    return -1_i32 as u32;
}
pub fn char_traits_to_int_type_171(c: LvalueRef<Const<i8>>) -> i32 {
    let c = c.const_cast();
    {
        return ((c.read()) as u8) as i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_to_int_type_173(c: LvalueRef<Const<i32>>) -> u32 {
    let c = c.const_cast();
    {
        {
            return (c.read()) as u32;
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_to_char_type_73(c: LvalueRef<Const<i32>>) -> i8 {
    let c = c.const_cast();
    return (c.read()) as i8;
}
pub fn char_traits_to_char_type_177(c: LvalueRef<Const<u32>>) -> i32 {
    let c = c.const_cast();
    return (c.read()) as i32;
}
pub fn char_traits_eq_int_type_72(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
pub fn char_traits_eq_int_type_176(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
pub fn char_traits_not_eof_220(c: LvalueRef<Const<i32>>) -> i32 {
    let c = c.const_cast();
    return if (c.read()) == (-1_i32 as i32) {
        0
    } else {
        c.read()
    };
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
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_locale {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_less_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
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
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<()> for std___cpp2rust_locale_facet {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_locale_facet {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_locale_facet {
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
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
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
impl Destructible for std_basic_iostream_char__Tr_ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_basic_iostream_char__Tr_::destroy is never defined")
    }
}
impl MoveAssignable for std_basic_iostream_char__Tr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_basic_iostream_char__Tr_::move_assign is never defined")
    }
}
impl Destructible for std_basic_iostream_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_basic_iostream_char__std_char_traits_char__::destroy is never defined")
    }
}
impl MoveAssignable for std_basic_iostream_char__std_char_traits_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_iostream_char__std_char_traits_char__::move_assign is never defined"
        )
    }
}
impl Destructible for std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std_basic_iostream_wchar_t__std_char_traits_wchar_t__::destroy is never defined"
        )
    }
}
impl MoveAssignable for std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_iostream_wchar_t__std_char_traits_wchar_t__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_istream_char__Tr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_basic_istream_char__Tr_::move_assign is never defined")
    }
}
impl MoveAssignable for std_basic_istringstream_char__Tr__std_allocator_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_istringstream_char__Tr__std_allocator_char__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_ostream_char__Tr_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_basic_ostream_char__Tr_::move_assign is never defined")
    }
}
impl MoveAssignable for std_basic_ostringstream_char__Tr__std_allocator_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_ostringstream_char__Tr__std_allocator_char__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_basic_streambuf_char__Tr_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_basic_streambuf_char__Tr_::copy_assign is never defined")
    }
}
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
impl CopyAssignable for std_basic_string_char__Tr__std_allocator_char__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__Tr__std_allocator_char__::copy_assign is never defined"
        )
    }
}
impl CopyAssignable for std_basic_string_char__std_char_traits_char___Al_char__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__std_char_traits_char___Al_char__::copy_assign is never defined"
        )
    }
}
impl CopyAssignable for std_basic_string_short__std_char_traits_short___std_allocator_short__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_short__std_char_traits_short___std_allocator_short__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_string_short__std_char_traits_short___std_allocator_short__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_short__std_char_traits_short___std_allocator_short__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__::copy_assign is never defined") } }
impl MoveAssignable for std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_basic_string_unsigned_char__std_char_traits_unsigned_char___std_allocator_unsigned_char__::move_assign is never defined") } }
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
impl MoveAssignable for std_basic_stringbuf_char__Tr__std_allocator_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_stringbuf_char__Tr__std_allocator_char__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_list_int__std_allocator_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = npos_55.with(|_| ());
    let _ = npos_58.with(|_| ());
    let _ = npos_61.with(|_| ());
    let _ = npos_81.with(|_| ());
    let _ = npos_93.with(|_| ());
    let _ = npos_95.with(|_| ());
    let _ = none_100.with(|_| ());
    let _ = ctype_101.with(|_| ());
    let _ = numeric_102.with(|_| ());
    let _ = collate_103.with(|_| ());
    let _ = time_104.with(|_| ());
    let _ = monetary_105.with(|_| ());
    let _ = messages_106.with(|_| ());
    let _ = all_107.with(|_| ());
    let _ = boolalpha_139.with(|_| ());
    let _ = dec_140.with(|_| ());
    let _ = fixed_141.with(|_| ());
    let _ = hex_142.with(|_| ());
    let _ = internal_143.with(|_| ());
    let _ = left_144.with(|_| ());
    let _ = oct_145.with(|_| ());
    let _ = right_146.with(|_| ());
    let _ = scientific_147.with(|_| ());
    let _ = showbase_148.with(|_| ());
    let _ = showpoint_149.with(|_| ());
    let _ = showpos_150.with(|_| ());
    let _ = skipws_151.with(|_| ());
    let _ = unitbuf_152.with(|_| ());
    let _ = uppercase_153.with(|_| ());
    let _ = adjustfield_154.with(|_| ());
    let _ = basefield_155.with(|_| ());
    let _ = floatfield_156.with(|_| ());
    let _ = badbit_157.with(|_| ());
    let _ = eofbit_75.with(|_| ());
    let _ = failbit_76.with(|_| ());
    let _ = goodbit_158.with(|_| ());
    let _ = app_159.with(|_| ());
    let _ = ate_160.with(|_| ());
    let _ = binary_161.with(|_| ());
    let _ = in_162.with(|_| ());
    let _ = out_163.with(|_| ());
    let _ = trunc_164.with(|_| ());
    let _ = __noreplace_165.with(|_| ());
    let _ = beg_166.with(|_| ());
    let _ = cur_167.with(|_| ());
    let _ = end_168.with(|_| ());
    let _ = upper_178.with(|_| ());
    let _ = lower_179.with(|_| ());
    let _ = alpha_180.with(|_| ());
    let _ = digit_181.with(|_| ());
    let _ = xdigit_182.with(|_| ());
    let _ = space_183.with(|_| ());
    let _ = print_184.with(|_| ());
    let _ = graph_185.with(|_| ());
    let _ = cntrl_186.with(|_| ());
    let _ = punct_187.with(|_| ());
    let _ = alnum_188.with(|_| ());
    let _ = blank_189.with(|_| ());
    let _ = table_size_190.with(|_| ());
    let _ = id_118.with(|_| ());
    let _ = id_120.with(|_| ());
    let _ = __cpp2rust_cin_buffer_194.with(|_| ());
    let _ = __cpp2rust_cout_buffer_196.with(|_| ());
    let _ = __cpp2rust_wcout_buffer_198.with(|_| ());
    let _ = cout_199.with(|_| ());
    let _ = __cpp2rust_cin_200.with(|_| ());
    let _ = cin_201.with(|_| ());
    let _ = wcout_202.with(|_| ());
}
