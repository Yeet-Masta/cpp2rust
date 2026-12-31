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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    pub fn constructor_2(this: Ptr<Self>, mut base: std___cpp2rust_tree_iterator_int__true_) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.const_cast();
        return this.with(|__s| __s.base_.clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        let position: Value<std___cpp2rust_tree_iterator_int__true_> =
            Rc::new(RefCell::new(this.with(|__s| __s.base_.clone())));
        std___cpp2rust_tree_iterator_int__true_::operator_dec_8(LvalueRef::bind(
            position.as_pointer(),
        ));
        return LvalueRef::bind(
            ({
                std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                    position.as_pointer(),
                ))
            })
            .const_cast(),
        );
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__> {
        let this = this.as_pointer();
        std___cpp2rust_tree_iterator_int__true_::operator_dec_8(LvalueRef::bind(field_ptr!(
            this, base_
        )));
        return LvalueRef::bind((this).clone());
    }
}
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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__
{
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Const<Vec<i8>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_P__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_P__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_P__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_P__true__ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = Ptr<P>;
    type Reference = LvalueRef<Const<P>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<i32>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<i32>, Value<Vec<i8>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true__ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<i32>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__>>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_0 = Rc::new(RefCell::new(
                    ({
                        std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__::base(
                            LvalueRef::bind((a).clone()),
                        )
                    })
                ))
            );
            temporary!(
                __tmp_1 = Rc::new(RefCell::new(
                    ({
                        std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__::base(
                            LvalueRef::bind((b).clone()),
                        )
                    })
                ))
            );
            operator_ne_1(
                LvalueRef::bind(__tmp_0.as_pointer()),
                LvalueRef::bind(__tmp_1.as_pointer()),
            )
        })
    };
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
pub struct std_less_P_ {}
impl std_less_P_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<P>>,
        b: LvalueRef<Const<P>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ P::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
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
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_int_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_int_::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: RvalueRef<Vec<i8>>,
) -> Ptr<std___cpp2rust_tree_node_std_basic_string_char__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_basic_string_char__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_tree_node_std_basic_string_char__::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: Ptr<i8>,
) -> Ptr<std___cpp2rust_tree_node_std_basic_string_char__> {
    let allocator = allocator.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_basic_string_char__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_tree_node_std_basic_string_char__::constructor_1_2(
                __p.clone(),
                (args).clone(),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<P>>>,
    args: RvalueRef<P>,
) -> Ptr<std___cpp2rust_tree_node_P_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_P_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_P_::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    args: RvalueRef<(Value<i32>, Value<Vec<i8>>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    args: RvalueRef<(Value<i32>, Value<Ptr<i8>>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    args_1: RvalueRef<i32>,
    args_2: Ptr<i8>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args_1).clone()),
                (args_2).clone(),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_int_::constructor_1_3(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___::constructor_1_4(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<std___cpp2rust_tree_node_std_basic_string_char__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_basic_string_char__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_tree_node_std_basic_string_char__::constructor_1_3(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_13(
    allocator: LvalueRef<Const<CxxAllocator<P>>>,
    args: LvalueRef<Const<P>>,
) -> Ptr<std___cpp2rust_tree_node_P_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_P_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_P_::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_14(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_tree_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_15(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_basic_string_char__>,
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
pub fn __cpp2rust_delete_16(
    allocator: LvalueRef<Const<CxxAllocator<P>>>,
    mut object: Ptr<std___cpp2rust_tree_node_P_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_17(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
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
pub fn __cpp2rust_copied_18(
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
pub fn __cpp2rust_copied_19(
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
pub fn __cpp2rust_copied_20(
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
pub fn __cpp2rust_copied_21(
    __return: Ptr<CxxAllocator<P>>,
    allocator: LvalueRef<Const<CxxAllocator<P>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_22(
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
pub fn __cpp2rust_same_allocator_23(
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
pub fn __cpp2rust_same_allocator_24(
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
pub fn __cpp2rust_same_allocator_25(
    a: LvalueRef<Const<CxxAllocator<P>>>,
    b: LvalueRef<Const<CxxAllocator<P>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_26(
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
pub fn __cpp2rust_takes_memory_27(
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
pub fn __cpp2rust_takes_memory_28(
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
pub fn __cpp2rust_takes_memory_29(
    a: LvalueRef<Const<CxxAllocator<P>>>,
    b: LvalueRef<Const<CxxAllocator<P>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_30(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_31(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_32(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<CxxAllocator<Vec<i8>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_33(
    allocator: LvalueRef<CxxAllocator<P>>,
    other: LvalueRef<CxxAllocator<P>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_34(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_35(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_36(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_37(
    allocator: LvalueRef<CxxAllocator<P>>,
    other: LvalueRef<Const<CxxAllocator<P>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_swap_allocators_38(
    a: LvalueRef<CxxAllocator<i32>>,
    b: LvalueRef<CxxAllocator<i32>>,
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
pub struct std___cpp2rust_key_of_set_P_ {}
impl std___cpp2rust_key_of_set_P_ {
    pub fn key(value: LvalueRef<Const<P>>) -> LvalueRef<Const<P>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__std_basic_string_char__ {}
impl std___cpp2rust_key_of_map_int__std_basic_string_char__ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_int_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<i32>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, __node_).write(other.with(|__s| __s.__node_.clone()));
        field!(this, __allocator_).write(other.with(|__s| __s.__allocator_.clone()));
        field!(other, __node_).write(Ptr::<std___cpp2rust_tree_node_int_>::null());
        field!(other, __allocator_).write(Ptr::<CxxAllocator<i32>>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut node: Ptr<std___cpp2rust_tree_node_int_> = this.with(|__s| __s.__node_.clone());
        field!(this, __node_).write(other.with(|__s| __s.__node_.clone()));
        field!(other, __node_).write((node).clone());
        let mut allocator: Ptr<CxxAllocator<i32>> = this.with(|__s| __s.__allocator_.clone());
        field!(this, __allocator_).write(other.with(|__s| __s.__allocator_.clone()));
        field!(other, __allocator_).write((allocator).clone());
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(RvalueRef::bind((other ).clone() )));
        ({
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(taken.as_pointer()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.__node_.clone())).is_null()) {
            ({
                __cpp2rust_delete_14(
                    LvalueRef::bind(this.with(|__s| __s.__allocator_.clone())),
                    this.with(|__s| __s.__node_.clone()),
                )
            });
        }
        {
            let __p = this.with(|__s| __s.__allocator_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn default() -> Self {
        {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
                __node_: Ptr::<std___cpp2rust_tree_node_int_>::null(),
                __allocator_: Ptr::<CxxAllocator<i32>>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_basic_string_char__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<Vec<i8>>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_basic_string_char__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<Vec<i8>>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<Vec<i8>> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_15 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_basic_string_char__>::null() , __allocator_ : Ptr::<CxxAllocator<Vec<i8>>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_P_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<P>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, __node_).write(other.with(|__s| __s.__node_.clone()));
        field!(this, __allocator_).write(other.with(|__s| __s.__allocator_.clone()));
        field!(other, __node_).write(Ptr::<std___cpp2rust_tree_node_P_>::null());
        field!(other, __allocator_).write(Ptr::<CxxAllocator<P>>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut node: Ptr<std___cpp2rust_tree_node_P_> = this.with(|__s| __s.__node_.clone());
        field!(this, __node_).write(other.with(|__s| __s.__node_.clone()));
        field!(other, __node_).write((node).clone());
        let mut allocator: Ptr<CxxAllocator<P>> = this.with(|__s| __s.__allocator_.clone());
        field!(this, __allocator_).write(other.with(|__s| __s.__allocator_.clone()));
        field!(other, __allocator_).write((allocator).clone());
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P__::constructor_3(RvalueRef::bind((other ).clone() )));
        ({
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(taken.as_pointer()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.__node_.clone())).is_null()) {
            ({
                __cpp2rust_delete_16(
                    LvalueRef::bind(this.with(|__s| __s.__allocator_.clone())),
                    this.with(|__s| __s.__node_.clone()),
                )
            });
        }
        {
            let __p = this.with(|__s| __s.__allocator_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P__ {
    fn default() -> Self {
        {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P__ {
                __node_: Ptr::<std___cpp2rust_tree_node_P_>::null(),
                __allocator_: Ptr::<CxxAllocator<P>>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > = this .with(|__s| __s . __node_ .clone()) ;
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
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_17 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char_____std_pair_const_int__std_basic_string_char____std_allocator_std_pair_const_int__std_basic_string_char____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub position: std___cpp2rust_tree_iterator_int__true_,
    #[offset(8)]
    pub inserted: bool,
    #[offset(16)]
    #[byte_size(16)]
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { position : <std___cpp2rust_tree_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { position : <std___cpp2rust_tree_iterator_std_basic_string_char___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_P__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P___
{
    #[offset(0)]
    #[byte_size(8)]
    pub position: std___cpp2rust_tree_iterator_P__true_,
    #[offset(8)]
    pub inserted: bool,
    #[offset(16)]
    #[byte_size(16)]
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_P__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_P__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_P__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_P__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P___ { position : <std___cpp2rust_tree_iterator_P__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_P___P__std_allocator_P__ >::default() , } } } }
pub fn __cpp2rust_equal_39(
    a: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    b: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_19 ( LvalueRef::bind(field_ptr!(a , __base) ) , )
        }),
    ));
    let j: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_19 ( LvalueRef::bind(field_ptr!(b , __base) ) , )
        }),
    ));
    'loop_: while {
        temporary!(__tmp_2: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_2 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_22 ( LvalueRef::bind(field_ptr!(a , __base) ) , )
                    })
                ))
            );
            operator_ne_1(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_2.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_3 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_22 ( LvalueRef::bind(field_ptr!(b , __base) ) , )
                    })
                ))
            );
            operator_ne_1(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_3.as_pointer()),
            )
        })
    } {
        if !((({
            std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(i.as_pointer()))
        })
        .const_cast()
        .read())
            == (({
                std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                    j.as_pointer(),
                ))
            })
            .const_cast()
            .read()))
        {
            return false;
        }
        std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(j.as_pointer()));
    }
    return {
        temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_22 ( LvalueRef::bind(field_ptr!(a , __base) ) , )
                    })
                ))
            );
            operator_eq_40(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_4.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_5 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_22 ( LvalueRef::bind(field_ptr!(b , __base) ) , )
                    })
                ))
            );
            operator_eq_40(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_5.as_pointer()),
            )
        })
    };
}
pub fn __cpp2rust_less_41(
    a: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    b: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_19 ( LvalueRef::bind(field_ptr!(a , __base) ) , )
        }),
    ));
    let j: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_19 ( LvalueRef::bind(field_ptr!(b , __base) ) , )
        }),
    ));
    'loop_: while {
        temporary!(__tmp_6: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_6 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_22 ( LvalueRef::bind(field_ptr!(a , __base) ) , )
                    })
                ))
            );
            operator_ne_1(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_6.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_7 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_22 ( LvalueRef::bind(field_ptr!(b , __base) ) , )
                    })
                ))
            );
            operator_ne_1(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_7.as_pointer()),
            )
        })
    } {
        if ((({
            std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(i.as_pointer()))
        })
        .const_cast()
        .read())
            < (({
                std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                    j.as_pointer(),
                ))
            })
            .const_cast()
            .read()))
        {
            return true;
        }
        if ((({
            std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(j.as_pointer()))
        })
        .const_cast()
        .read())
            < (({
                std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                    i.as_pointer(),
                ))
            })
            .const_cast()
            .read()))
        {
            return false;
        }
        std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(j.as_pointer()));
    }
    return {
        temporary!(__tmp_8: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_8 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_22 ( LvalueRef::bind(field_ptr!(a , __base) ) , )
                    })
                ))
            );
            operator_eq_40(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_8.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_9 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_22 ( LvalueRef::bind(field_ptr!(b , __base) ) , )
                    })
                ))
            );
            operator_ne_1(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_9.as_pointer()),
            )
        })
    };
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
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((args.read()));
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((args.read()));
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((args.read()));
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
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: Ptr<i8>) {
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write({
            let mut __bytes = (args).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
}
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<Const<Vec<i8>>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct std___cpp2rust_tree_node_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_basic_string_char__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_basic_string_char__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_basic_string_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_basic_string_char__>(offset_of_field!(
                std___cpp2rust_tree_node_std_basic_string_char__,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl std___cpp2rust_tree_node_P_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<P>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((*args.upgrade().deref()));
    }
}
impl std___cpp2rust_tree_node_P_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<P>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((*args.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_P_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: P,
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_P_ {
    fn upcast(__p: Ptr<std___cpp2rust_tree_node_P_>) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_P_> for std___cpp2rust_tree_link {
    fn downcast(__p: Ptr<std___cpp2rust_tree_link>) -> Ptr<std___cpp2rust_tree_node_P_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_P_>(offset_of_field!(
                std___cpp2rust_tree_node_P_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<Vec<i8>>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<Ptr<i8>>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub fn constructor_1_3(this: Ptr<Self>, args_0: RvalueRef<i32>, args_1: Ptr<i8>) {
        let args_0 = args_0.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((
            Rc::new(RefCell::new((args_0.read()))),
            Rc::new(RefCell::new(
                ({
                    let mut __bytes = (args_1).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }),
            )),
        ));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub fn constructor_1_4(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<i32>, Value<Vec<i8>>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base)))
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
    }
}
pub fn __cpp2rust_tree_next_42(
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
pub fn __cpp2rust_tree_previous_43(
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
pub fn __cpp2rust_tree_replace_44(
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
pub fn __cpp2rust_tree_rotate_left_45(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_44((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_46(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_44((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_47(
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
                ({ __cpp2rust_tree_rotate_left_45((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_46((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_46((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_45((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
pub fn __cpp2rust_tree_is_black_48(mut link: Ptr<std___cpp2rust_tree_link>) -> bool {
    return ((link).is_null()) || (!(link.with(|__s| __s.red)));
}
pub fn __cpp2rust_tree_erase_49(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    if ({ (link).clone() } == { header.with(|__s| __s.left.clone()) }) {
        let __rhs = if ({ header.with(|__s| __s.left.clone()) } == {
            header.with(|__s| __s.right.clone())
        }) {
            (header).clone()
        } else {
            ({ __cpp2rust_tree_next_42((link).clone()) })
        };
        field!(header, left).write(__rhs);
        if ({ header.with(|__s| __s.left.clone()) } == { (header).clone() }) {
            field!(header, right).write((header).clone());
        }
    } else if ({ (link).clone() } == { header.with(|__s| __s.right.clone()) }) {
        let __rhs = ({ __cpp2rust_tree_previous_43((link).clone()) });
        field!(header, right).write(__rhs);
    }
    let mut child: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
    let mut parent: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
    let mut was_black: bool = false;
    if ((link.with(|__s| __s.left.clone())).is_null())
        || ((link.with(|__s| __s.right.clone())).is_null())
    {
        child = if !((link.with(|__s| __s.left.clone())).is_null()) {
            link.with(|__s| __s.left.clone())
        } else {
            link.with(|__s| __s.right.clone())
        };
        parent = link.with(|__s| __s.parent.clone());
        was_black = !(link.with(|__s| __s.red));
        ({ __cpp2rust_tree_replace_44((header).clone(), (link).clone(), (child).clone()) });
    } else {
        let mut next: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
        'loop_: while !((next.with(|__s| __s.left.clone())).is_null()) {
            next = next.with(|__s| __s.left.clone());
        }
        child = next.with(|__s| __s.right.clone());
        was_black = !(next.with(|__s| __s.red));
        if ({ next.with(|__s| __s.parent.clone()) } == { (link).clone() }) {
            parent = (next).clone();
        } else {
            parent = next.with(|__s| __s.parent.clone());
            ({ __cpp2rust_tree_replace_44((header).clone(), (next).clone(), (child).clone()) });
            field!(next, right).write(link.with(|__s| __s.right.clone()));
            field!(next.with(|__s| __s.right.clone()), parent).write((next).clone());
        }
        ({ __cpp2rust_tree_replace_44((header).clone(), (link).clone(), (next).clone()) });
        field!(next, left).write(link.with(|__s| __s.left.clone()));
        field!(next.with(|__s| __s.left.clone()), parent).write((next).clone());
        field!(next, red).write(link.with(|__s| __s.red));
    }
    if !(was_black) {
        return;
    }
    'loop_: while ({ (child).clone() } != { header.with(|__s| __s.parent.clone()) })
        && ({ __cpp2rust_tree_is_black_48((child).clone()) })
    {
        if ({ (child).clone() } == { parent.with(|__s| __s.left.clone()) }) {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.right.clone());
            if sibling.with(|__s| __s.red) {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                ({ __cpp2rust_tree_rotate_left_45((header).clone(), (parent).clone()) });
                sibling = parent.with(|__s| __s.right.clone());
            }
            if ({ __cpp2rust_tree_is_black_48(sibling.with(|__s| __s.left.clone())) })
                && ({ __cpp2rust_tree_is_black_48(sibling.with(|__s| __s.right.clone())) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = parent.with(|__s| __s.parent.clone());
                continue 'loop_;
            }
            if ({ __cpp2rust_tree_is_black_48(sibling.with(|__s| __s.right.clone())) }) {
                field!(sibling.with(|__s| __s.left.clone()), red).write(false);
                field!(sibling, red).write(true);
                ({ __cpp2rust_tree_rotate_right_46((header).clone(), (sibling).clone()) });
                sibling = parent.with(|__s| __s.right.clone());
            }
            field!(sibling, red).write(parent.with(|__s| __s.red));
            field!(parent, red).write(false);
            field!(sibling.with(|__s| __s.right.clone()), red).write(false);
            ({ __cpp2rust_tree_rotate_left_45((header).clone(), (parent).clone()) });
        } else {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.left.clone());
            if sibling.with(|__s| __s.red) {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                ({ __cpp2rust_tree_rotate_right_46((header).clone(), (parent).clone()) });
                sibling = parent.with(|__s| __s.left.clone());
            }
            if ({ __cpp2rust_tree_is_black_48(sibling.with(|__s| __s.left.clone())) })
                && ({ __cpp2rust_tree_is_black_48(sibling.with(|__s| __s.right.clone())) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = parent.with(|__s| __s.parent.clone());
                continue 'loop_;
            }
            if ({ __cpp2rust_tree_is_black_48(sibling.with(|__s| __s.left.clone())) }) {
                field!(sibling.with(|__s| __s.right.clone()), red).write(false);
                field!(sibling, red).write(true);
                ({ __cpp2rust_tree_rotate_left_45((header).clone(), (sibling).clone()) });
                sibling = parent.with(|__s| __s.left.clone());
            }
            field!(sibling, red).write(parent.with(|__s| __s.red));
            field!(parent, red).write(false);
            field!(sibling.with(|__s| __s.left.clone()), red).write(false);
            ({ __cpp2rust_tree_rotate_right_46((header).clone(), (parent).clone()) });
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
        let __rhs = ({ __cpp2rust_tree_next_42(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_int__true_ = (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_42(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_previous_43(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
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
pub struct std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field_ref!(
                (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                    __p.derived_ptr::<std___cpp2rust_tree_node_std_basic_string_char__>(
                        offset_of_field!(std___cpp2rust_tree_node_std_basic_string_char__, __base),
                    )
                }),
                value
            )
            .as_pointer(),
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_basic_string_char___true_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_42(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_basic_string_char___true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_42(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Const<Vec<i8>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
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
pub struct std___cpp2rust_tree_iterator_P__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_P__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<P>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone()))
                .map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_P_>(
                    offset_of_field!(std___cpp2rust_tree_node_P_, __base)
                )),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_P__true_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_42(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_P__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_P__true_ = (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_42(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_P__true_ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = Ptr<P>;
    type Reference = LvalueRef<Const<P>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_P__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_P__true_ {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<Vec<i8>>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , value) ) ;
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<Vec<i8>>)> {
        let this = this.const_cast();
        return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>
    {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_42(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ = (( * this .upgrade().deref() ) ).clone() ;
        let __rhs = ({ __cpp2rust_tree_next_42(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Vec<i8>>);
    type Pointer = Ptr<(Value<i32>, Value<Vec<i8>>)>;
    type Reference = LvalueRef<(Value<i32>, Value<Vec<i8>>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Vec<i8>>);
    type Pointer = Ptr<(Value<i32>, Value<Vec<i8>>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_40(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_1(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_50(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_51(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_P__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_P__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_52(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub  fn constructor_4_1(this: Ptr<Self>, first: ParameterObject<RandomAccessIterator<i32> >, last: ParameterObject<RandomAccessIterator<i32> >, ) { let first = first.as_pointer(); let last = last.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
{ temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_10, Constructor::construct((__tmp_10.as_pointer()), (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_11, Constructor::construct((__tmp_11.as_pointer()), (((last ).clone()).bind_lvalue_const(),)) ); std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_42_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____0 ( LvalueRef::bind(this.clone()) , ParameterObject::bind(__tmp_10.as_pointer()) , ParameterObject::bind(__tmp_11.as_pointer()) , ) } ) } ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_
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
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<i32> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_42_const_int_ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_18 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn operator_assign_17 ( this: LvalueRef<Self> , values : ParameterObject<CxxInitializerList<i32> > , ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let values = values.as_pointer(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_42_const_int_ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn begin_19 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn rbegin_24 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ { let this = this.as_pointer(); return { let __v: Value<std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn rend_27 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ { let this = this.as_pointer(); return { let __v: Value<std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(this.clone()) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , compare_) ).bind_lvalue(), (field_ptr!(other , compare_) ).bind_lvalue()) ;
( { __cpp2rust_swap_allocators_38 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
} pub fn insert_38 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > , value: RvalueRef<i32 >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_75_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn erase_46 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_int__true_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_tree_link > = ( { __cpp2rust_tree_next_42 ( (position . __link_ ).clone() , ) } ) ;
;
;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) } ) , ) } ) ;
return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_47 ( this: LvalueRef<Self> , first : std___cpp2rust_tree_iterator_int__true_ , last : std___cpp2rust_tree_iterator_int__true_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_tree_iterator_int__true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_tree_iterator_int__true_ >  = Rc::new(RefCell::new(last)) ;
if { temporary!(__tmp_12: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_13: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( ( { temporary!(__tmp_12 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_40 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( __tmp_12.as_pointer() ) , ) } ) ) && ( ( { temporary!(__tmp_13 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_40 ( LvalueRef ::bind ( last .as_pointer() ) , LvalueRef ::bind ( __tmp_13.as_pointer() ) , ) } ) ) } { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
return ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ;
} 'loop_: while ( { operator_ne_1 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) { MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::erase_46 ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , ) } ) ))).as_pointer()).bind_rvalue()).as_pointer() ;
} return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_48 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); object!(range, ((Value<std___cpp2rust_tree_iterator_int__true_>, Value<std___cpp2rust_tree_iterator_int__true_>) ), |range| ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::equal_range_62 ( LvalueRef::bind(this.clone()) , range.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ); ;
;
let mut old_size : usize = this .with(|__s| __s . size_ ) ;
;
;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::erase_47 ( LvalueRef::bind(this.clone()) , { ((*((*range.borrow()) ).0.borrow()) ).clone()  } , { ((*((*range.borrow()) ).1.borrow()) ).clone()  } , ) } ) ;
return ( old_size ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) ;
} pub fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__find_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn upper_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__upper_bound_80_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn equal_range_62 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<std___cpp2rust_tree_iterator_int__true_>) > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::upper_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) )))) ) ;
return ;
;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.as_pointer(); ( { __cpp2rust_tree_erase_49 ( this .with(|__s| __s . header_ .clone()) , (link ).clone() , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_14: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_14 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_1 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_14.as_pointer() ) , ) } ) } { 'for_body: { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_75_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) , ) } ) ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_43 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_47 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); { return { temporary!(__tmp_15: Value<(Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_15, ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_15.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_75_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_42_const_int_ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< i32 > , mut last : Ptr< i32 > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_75_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , ) } ) ;
first . prefix_inc () ;
} } pub fn insert_42_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____0 ( this: LvalueRef<Self> , first : ParameterObject<RandomAccessIterator<i32> > , last : ParameterObject<RandomAccessIterator<i32> > , ) { let first = first.as_pointer(); let last = last.as_pointer(); let this = this.as_pointer(); 'loop_: while NotEqualComparable::is_not_equal(((first ).clone()).bind_lvalue_const(), ((last ).clone()).bind_lvalue_const()) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_75_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , ) } ) , ) } ) ;
PrefixIncrement::prefix_increment(((first ).clone()).bind_lvalue()).as_pointer() ;
} } fn __new_75_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __upper_bound_80_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __find_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_35 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_30 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_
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
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_20 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn insert_38 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_>, Value<bool>) > , value: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_75_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__count_82_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_16: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_16 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_50 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_16.as_pointer() ) , ) } ) } { 'for_body: { ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_75_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_basic_string_char___true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) , ) } ) ;
} std___cpp2rust_tree_iterator_std_basic_string_char___true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( field_ref!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_basic_string_char__>(offset_of_field!(std___cpp2rust_tree_node_std_basic_string_char__, __base))) , value).as_pointer() ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_43 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( field_ref!(node , value).as_pointer() ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_47 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( field_ref!(node , value).as_pointer() ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ = ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( field_ref!(node , value).as_pointer() ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this = this.as_pointer(); { return { temporary!(__tmp_17: Value<(Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_17, ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_17.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_basic_string_char__>(offset_of_field!(std___cpp2rust_tree_node_std_basic_string_char__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_75_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ref!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_basic_string_char__>(offset_of_field!(std___cpp2rust_tree_node_std_basic_string_char__, __base))) , value).as_pointer() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn emplace_44_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_>, Value<bool>) > , args : Ptr< i8 > , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__insert_node ( LvalueRef::bind(this.clone()) , __return.clone() , ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_75_const_char__ref_arr2arr ( LvalueRef::bind(this.clone()) , (args ).clone() , ) } ) , ) } ) ;
return ;
;
} fn __new_75_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_const_char__ref_arr2arr ( this: LvalueRef<Const<Self>> , args : Ptr< i8 > , ) -> Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > { let this = this.const_cast(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (args ).clone() , ) } ) ;
} fn __new_75_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_node_std_basic_string_char__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __upper_bound_80_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __count_82_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut last : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__upper_bound_80_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
let mut count : usize = 0_usize ;
;
;
{ let mut link : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
'loop_: while ({ (link ).clone() } != { (last ).clone() }) { 'for_body: { count . prefix_inc () ;
} link = ( { __cpp2rust_tree_next_42 ( (link ).clone() , ) } ) ;
} } return count ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_36 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_32 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_P_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<P>,
}
impl std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, header_).write(Ptr::alloc(<std___cpp2rust_tree_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, compare_).write(<std_less_P_>::default());
        field!(this, allocator_).write(CxxAllocator::zero_init());
        ({
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__reset ( LvalueRef::bind(this.clone()) , )
        });
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_ >>,
    ) {
        let other = other.const_cast();
        field!(this, header_).write(Ptr::alloc(<std___cpp2rust_tree_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, compare_).write(other.with(|__s| __s.compare_));
        ({
            __cpp2rust_copied_21(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        });
        ({
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__reset ( LvalueRef::bind(this.clone()) , )
        });
        ({
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
        });
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        other: RvalueRef<std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_ >,
    ) {
        let other = other.as_pointer();
        field!(this, header_).write(other.with(|__s| __s.header_.clone()));
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, compare_).write(other.with(|__s| __s.compare_));
        field!(this, allocator_).write(Default::default());
        let __rhs = Ptr::alloc(<std___cpp2rust_tree_link>::default());
        field!(other, header_).write(__rhs);
        ({
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__reset ( LvalueRef::bind((other ).clone()) , )
        });
    }
    pub fn begin_18(this: LvalueRef<Self>) -> std___cpp2rust_tree_iterator_P__true_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_tree_iterator_P__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_tree_iterator_P__true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.header_.clone())
                    .with(|__s| __s.left.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_21(this: LvalueRef<Self>) -> std___cpp2rust_tree_iterator_P__true_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_tree_iterator_P__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_tree_iterator_P__true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.header_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , )
        });
        ({
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__reset ( LvalueRef::bind(this.clone()) , )
        });
    }
    pub fn insert_38(
        this: LvalueRef<Self>,
        __return: Ptr<(Value<std___cpp2rust_tree_iterator_P__true_>, Value<bool>)>,
        value: RvalueRef<P>,
    ) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            let mut parent: Ptr<std___cpp2rust_tree_link> = ({
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_P_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , )
            });
            if (parent).is_null() {
                __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_P_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
                return;
            }
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , ( { std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__new_75_struct_P ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn lower_bound_58(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<P>>,
    ) -> std___cpp2rust_tree_iterator_P__true_ {
        let this = this.as_pointer();
        let key = key.const_cast();
        return {
            let __v: Value<std___cpp2rust_tree_iterator_P__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_tree_iterator_P__true_::constructor_2(
                __v.as_pointer(),
                ({
                    std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__lower_bound_79_struct_P ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , )
                }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __delete(this: LvalueRef<Const<Self>>, mut node: Ptr<std___cpp2rust_tree_node_P_>) {
        let this = this.const_cast();
        ({
            __cpp2rust_delete_16(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        });
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_ >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({
            __cpp2rust_same_allocator_25(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        }) {
            swap(
                (field_ptr!(this, header_)).bind_lvalue(),
                (field_ptr!(other, header_)).bind_lvalue(),
            );
            swap(
                ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            );
            return;
        }
        {
            let position: Value<std___cpp2rust_tree_iterator_P__true_> = Rc::new(RefCell::new(
                ({
                    std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::begin_18 ( LvalueRef::bind((other ).clone()) , )
                }),
            ));
            'loop_: while {
                temporary!(__tmp_18: Value<std___cpp2rust_tree_iterator_P__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_18 = Rc::new(RefCell::new(
                            ({
                                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::end_21 ( LvalueRef::bind((other ).clone()) , )
                            })
                        ))
                    );
                    operator_ne_51(
                        LvalueRef::bind(position.as_pointer()),
                        LvalueRef::bind(__tmp_18.as_pointer()),
                    )
                })
            } {
                'for_body: {
                    ({
                        std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__new_75_struct_P ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_P__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) , )
                    });
                }
                std___cpp2rust_tree_iterator_P__true_::operator_inc_6(LvalueRef::bind(
                    position.as_pointer(),
                ));
            }
        }
        ({
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::clear ( LvalueRef::bind((other ).clone()) , )
        });
    }
    fn __key(mut link: Ptr<std___cpp2rust_tree_link>) -> LvalueRef<Const<P>> {
        return LvalueRef::bind(
            ({
                std___cpp2rust_key_of_set_P_::key(LvalueRef::bind(field_ptr!(
                    (link).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_P_>(
                        offset_of_field!(std___cpp2rust_tree_node_P_, __base)
                    )),
                    value
                )))
            })
            .const_cast(),
        );
    }
    fn __unique_parent(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<P>>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        let this = this.const_cast();
        let key = key.const_cast();
        let mut parent: Ptr<std___cpp2rust_tree_link> = this.with(|__s| __s.header_.clone());
        let mut link: Ptr<std___cpp2rust_tree_link> = this
            .with(|__s| __s.header_.clone())
            .with(|__s| __s.parent.clone());
        let mut left: bool = true;
        'loop_: while !((link).is_null()) {
            parent = (link).clone();
            left = ({
                std_less_P_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , )
            });
            link = if left {
                link.with(|__s| __s.left.clone())
            } else {
                link.with(|__s| __s.right.clone())
            };
        }
        let mut previous: Ptr<std___cpp2rust_tree_link> = (parent).clone();
        if left {
            if ({ (parent).clone() } == {
                this.with(|__s| __s.header_.clone())
                    .with(|__s| __s.left.clone())
            }) {
                return parent;
            }
            previous = ({ __cpp2rust_tree_previous_43((parent).clone()) });
        }
        return if ({
            std_less_P_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , )
        }) {
            parent
        } else {
            Ptr::<std___cpp2rust_tree_link>::null()
        };
    }
    fn __attach(
        this: LvalueRef<Self>,
        mut parent: Ptr<std___cpp2rust_tree_link>,
        mut node: Ptr<std___cpp2rust_tree_node_P_>,
    ) -> std___cpp2rust_tree_iterator_P__true_ {
        let this = this.as_pointer();
        let mut left: bool = ({ (parent).clone() } == { this.with(|__s| __s.header_.clone()) })
            || ({
                std_less_P_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_P_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , )
            });
        ({
            __cpp2rust_tree_insert_47(
                this.with(|__s| __s.header_.clone()),
                (parent).clone(),
                left,
                (node).map_non_null(|__p| field_ptr!(__p, __base)),
            )
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_tree_iterator_P__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_tree_iterator_P__true_::constructor_2(
                __v.as_pointer(),
                (node).map_non_null(|__p| field_ptr!(__p, __base)),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __insert_node(
        this: LvalueRef<Self>,
        __return: Ptr<(Value<std___cpp2rust_tree_iterator_P__true_>, Value<bool>)>,
        mut node: Ptr<std___cpp2rust_tree_node_P_>,
    ) {
        let this = this.as_pointer();
        {
            let mut parent: Ptr<std___cpp2rust_tree_link> = ({
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_P_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , )
            });
            if (parent).is_null() {
                let mut position: std___cpp2rust_tree_iterator_P__true_ = ({
                    std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_P_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , )
                });
                ({
                    std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , )
                });
                __return.write((
                    Rc::new(RefCell::new(((position).clone()))),
                    Rc::new(RefCell::new((false))),
                ));
                return;
            }
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __insert_hint(
        this: LvalueRef<Self>,
        mut hint: std___cpp2rust_tree_iterator_P__true_,
        mut node: Ptr<std___cpp2rust_tree_node_P_>,
    ) -> std___cpp2rust_tree_iterator_P__true_ {
        let this = this.as_pointer();
        {
            return {
                temporary!(__tmp_19: Value<(Value<std___cpp2rust_tree_iterator_P__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ((*((*temporary!(__tmp_19, ( { std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_19.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this.with(|__s| __s.header_.clone()), parent)
            .write(Ptr::<std___cpp2rust_tree_link>::null());
        field!(this.with(|__s| __s.header_.clone()), left)
            .write(this.with(|__s| __s.header_.clone()));
        field!(this.with(|__s| __s.header_.clone()), right)
            .write(this.with(|__s| __s.header_.clone()));
        field!(this, size_).write(0_usize);
    }
    fn __destroy(this: LvalueRef<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        let this = this.as_pointer();
        'loop_: while !((link).is_null()) {
            ({
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , )
            });
            let mut left: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
            ({
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_P_>(offset_of_field!(std___cpp2rust_tree_node_P_, __base))) , )
            });
            link = (left).clone();
        }
    }
    fn __copy(
        this: LvalueRef<Self>,
        mut from: Ptr<std___cpp2rust_tree_link>,
        mut parent: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        let this = this.as_pointer();
        let mut top: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
        'loop_: while !((from).is_null()) {
            let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__new_75_const_struct_P_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_P_>(offset_of_field!(std___cpp2rust_tree_node_P_, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
            field!(link, red).write(from.with(|__s| __s.red));
            field!(link, parent).write((parent).clone());
            if (top).is_null() {
                top = (link).clone();
            } else {
                field!(parent, left).write((link).clone());
            }
            let __rhs = ({
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , )
            });
            field!(link, right).write(__rhs);
            parent = (link).clone();
            from = from.with(|__s| __s.left.clone());
        }
        return top;
    }
    fn __copy_from(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_ >>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        if (other.with(|__s| __s.size_) == 0_usize) {
            return;
        }
        let __rhs = ({
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , )
        });
        field!(this.with(|__s| __s.header_.clone()), parent).write(__rhs);
        field!(this.with(|__s| __s.header_.clone()), left).write(
            this.with(|__s| __s.header_.clone())
                .with(|__s| __s.parent.clone()),
        );
        'loop_: while !((this
            .with(|__s| __s.header_.clone())
            .with(|__s| __s.left.clone())
            .with(|__s| __s.left.clone()))
        .is_null())
        {
            field!(this.with(|__s| __s.header_.clone()), left).write(
                this.with(|__s| __s.header_.clone())
                    .with(|__s| __s.left.clone())
                    .with(|__s| __s.left.clone()),
            );
        }
        field!(this.with(|__s| __s.header_.clone()), right).write(
            this.with(|__s| __s.header_.clone())
                .with(|__s| __s.parent.clone()),
        );
        'loop_: while !((this
            .with(|__s| __s.header_.clone())
            .with(|__s| __s.right.clone())
            .with(|__s| __s.right.clone()))
        .is_null())
        {
            field!(this.with(|__s| __s.header_.clone()), right).write(
                this.with(|__s| __s.header_.clone())
                    .with(|__s| __s.right.clone())
                    .with(|__s| __s.right.clone()),
            );
        }
        field!(this, size_).write(other.with(|__s| __s.size_));
    }
    fn __new_75_struct_P(
        this: LvalueRef<Const<Self>>,
        args: RvalueRef<P>,
    ) -> Ptr<std___cpp2rust_tree_node_P_> {
        let this = this.const_cast();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_node_6(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    fn __new_75_const_struct_P_ref(
        this: LvalueRef<Const<Self>>,
        args: LvalueRef<Const<P>>,
    ) -> Ptr<std___cpp2rust_tree_node_P_> {
        let this = this.const_cast();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_node_13(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    fn __lower_bound_79_struct_P(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<P>>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        let this = this.const_cast();
        let key = key.const_cast();
        let mut bound: Ptr<std___cpp2rust_tree_link> = this.with(|__s| __s.header_.clone());
        let mut link: Ptr<std___cpp2rust_tree_link> = this
            .with(|__s| __s.header_.clone())
            .with(|__s| __s.parent.clone());
        'loop_: while !((link).is_null()) {
            if !({
                std_less_P_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , )
            }) {
                bound = (link).clone();
                link = link.with(|__s| __s.left.clone());
            } else {
                link = link.with(|__s| __s.right.clone());
            }
        }
        return bound;
    }
}
impl Destructible
    for std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , )
        });
        this.with(|__s| __s.header_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable
    for std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_
{
    fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_ >{
        let this = this.as_pointer();
        let other = other.const_cast();
        if (this != (other)) {
            ({
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::clear ( LvalueRef::bind(this.clone()) , )
            });
            field!(this, compare_).write(other.with(|__s| __s.compare_));
            ({
                __cpp2rust_copy_allocator_37(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
            ({
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable
    for std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_
{
    fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_ >, ) -> LvalueRef<std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_ >{
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            ({
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::clear ( LvalueRef::bind(this.clone()) , )
            });
            if ({
                __cpp2rust_takes_memory_29(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    __cpp2rust_move_allocator_33(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                });
                swap(
                    (field_ptr!(this, header_)).bind_lvalue(),
                    (field_ptr!(other, header_)).bind_lvalue(),
                );
                swap(
                    ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                    ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                );
            } else {
                ({
                    std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                });
            }
            field!(this, compare_).write(other.with(|__s| __s.compare_));
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: Rev,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_ {
    pub fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<i32>>) {
        let values = values.as_pointer();
        field!(this, header_).write(Ptr::alloc(<std___cpp2rust_tree_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, compare_).write(<Rev>::default());
        field!(this, allocator_).write(CxxAllocator::zero_init());
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , )
        });
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::insert_42_const_int_ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , )
        });
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_ >>,
    ) {
        let other = other.const_cast();
        field!(this, header_).write(Ptr::alloc(<std___cpp2rust_tree_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, compare_).write(other.with(|__s| __s.compare_));
        ({
            __cpp2rust_copied_18(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        });
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , )
        });
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
        });
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_ >,
    ) {
        let other = other.as_pointer();
        field!(this, header_).write(other.with(|__s| __s.header_.clone()));
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, compare_).write(other.with(|__s| __s.compare_));
        field!(this, allocator_).write(Default::default());
        let __rhs = Ptr::alloc(<std___cpp2rust_tree_link>::default());
        field!(other, header_).write(__rhs);
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__reset ( LvalueRef::bind((other ).clone()) , )
        });
    }
    pub fn begin_18(this: LvalueRef<Self>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_tree_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_tree_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.header_.clone())
                    .with(|__s| __s.left.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_19(this: LvalueRef<Const<Self>>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_tree_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_tree_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.header_.clone())
                    .with(|__s| __s.left.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_21(this: LvalueRef<Self>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_tree_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_tree_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.header_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_22(this: LvalueRef<Const<Self>>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_tree_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_tree_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.header_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , )
        });
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , )
        });
    }
    pub fn lower_bound_58(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_pointer();
        let key = key.const_cast();
        return {
            let __v: Value<std___cpp2rust_tree_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_tree_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                ({
                    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , )
                }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __delete(this: LvalueRef<Const<Self>>, mut node: Ptr<std___cpp2rust_tree_node_int_>) {
        let this = this.const_cast();
        ({
            __cpp2rust_delete_14(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        });
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_ >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({
            __cpp2rust_same_allocator_22(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        }) {
            swap(
                (field_ptr!(this, header_)).bind_lvalue(),
                (field_ptr!(other, header_)).bind_lvalue(),
            );
            swap(
                ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            );
            return;
        }
        {
            let position: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(
                ({
                    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::begin_18 ( LvalueRef::bind((other ).clone()) , )
                }),
            ));
            'loop_: while {
                temporary!(__tmp_20: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_20 = Rc::new(RefCell::new(
                            ({
                                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::end_21 ( LvalueRef::bind((other ).clone()) , )
                            })
                        ))
                    );
                    operator_ne_1(
                        LvalueRef::bind(position.as_pointer()),
                        LvalueRef::bind(__tmp_20.as_pointer()),
                    )
                })
            } {
                'for_body: {
                    ({
                        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__new_75_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) , )
                    });
                }
                std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                    position.as_pointer(),
                ));
            }
        }
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::clear ( LvalueRef::bind((other ).clone()) , )
        });
    }
    fn __key(mut link: Ptr<std___cpp2rust_tree_link>) -> LvalueRef<Const<i32>> {
        return LvalueRef::bind(
            ({
                std___cpp2rust_key_of_set_int_::key(LvalueRef::bind(field_ptr!(
                    (link).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(
                        offset_of_field!(std___cpp2rust_tree_node_int_, __base)
                    )),
                    value
                )))
            })
            .const_cast(),
        );
    }
    fn __unique_parent(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<i32>>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        let this = this.const_cast();
        let key = key.const_cast();
        let mut parent: Ptr<std___cpp2rust_tree_link> = this.with(|__s| __s.header_.clone());
        let mut link: Ptr<std___cpp2rust_tree_link> = this
            .with(|__s| __s.header_.clone())
            .with(|__s| __s.parent.clone());
        let mut left: bool = true;
        'loop_: while !((link).is_null()) {
            parent = (link).clone();
            left = ({
                Rev :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , (key.read()) , ((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__key ( (link ).clone() , ) } ) ).const_cast().read()) , )
            });
            link = if left {
                link.with(|__s| __s.left.clone())
            } else {
                link.with(|__s| __s.right.clone())
            };
        }
        let mut previous: Ptr<std___cpp2rust_tree_link> = (parent).clone();
        if left {
            if ({ (parent).clone() } == {
                this.with(|__s| __s.header_.clone())
                    .with(|__s| __s.left.clone())
            }) {
                return parent;
            }
            previous = ({ __cpp2rust_tree_previous_43((parent).clone()) });
        }
        return if ({
            Rev :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , ((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__key ( previous , ) } ) ).const_cast().read()) , (key.read()) , )
        }) {
            parent
        } else {
            Ptr::<std___cpp2rust_tree_link>::null()
        };
    }
    fn __attach(
        this: LvalueRef<Self>,
        mut parent: Ptr<std___cpp2rust_tree_link>,
        mut node: Ptr<std___cpp2rust_tree_node_int_>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_pointer();
        let mut left: bool = ({ (parent).clone() } == { this.with(|__s| __s.header_.clone()) })
            || ({
                Rev :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , ((( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast().read()) , ((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__key ( (parent ).clone() , ) } ) ).const_cast().read()) , )
            });
        ({
            __cpp2rust_tree_insert_47(
                this.with(|__s| __s.header_.clone()),
                (parent).clone(),
                left,
                (node).map_non_null(|__p| field_ptr!(__p, __base)),
            )
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_tree_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_tree_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                (node).map_non_null(|__p| field_ptr!(__p, __base)),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __insert_node(
        this: LvalueRef<Self>,
        __return: Ptr<(Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>)>,
        mut node: Ptr<std___cpp2rust_tree_node_int_>,
    ) {
        let this = this.as_pointer();
        {
            let mut parent: Ptr<std___cpp2rust_tree_link> = ({
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , )
            });
            if (parent).is_null() {
                let mut position: std___cpp2rust_tree_iterator_int__true_ = ({
                    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , )
                });
                ({
                    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , )
                });
                __return.write((
                    Rc::new(RefCell::new(((position).clone()))),
                    Rc::new(RefCell::new((false))),
                ));
                return;
            }
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __insert_hint(
        this: LvalueRef<Self>,
        mut hint: std___cpp2rust_tree_iterator_int__true_,
        mut node: Ptr<std___cpp2rust_tree_node_int_>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_pointer();
        {
            return {
                temporary!(__tmp_21: Value<(Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ((*((*temporary!(__tmp_21, ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_21.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this.with(|__s| __s.header_.clone()), parent)
            .write(Ptr::<std___cpp2rust_tree_link>::null());
        field!(this.with(|__s| __s.header_.clone()), left)
            .write(this.with(|__s| __s.header_.clone()));
        field!(this.with(|__s| __s.header_.clone()), right)
            .write(this.with(|__s| __s.header_.clone()));
        field!(this, size_).write(0_usize);
    }
    fn __destroy(this: LvalueRef<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        let this = this.as_pointer();
        'loop_: while !((link).is_null()) {
            ({
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , )
            });
            let mut left: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
            ({
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , )
            });
            link = (left).clone();
        }
    }
    fn __copy(
        this: LvalueRef<Self>,
        mut from: Ptr<std___cpp2rust_tree_link>,
        mut parent: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        let this = this.as_pointer();
        let mut top: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
        'loop_: while !((from).is_null()) {
            let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__new_75_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
            field!(link, red).write(from.with(|__s| __s.red));
            field!(link, parent).write((parent).clone());
            if (top).is_null() {
                top = (link).clone();
            } else {
                field!(parent, left).write((link).clone());
            }
            let __rhs = ({
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , )
            });
            field!(link, right).write(__rhs);
            parent = (link).clone();
            from = from.with(|__s| __s.left.clone());
        }
        return top;
    }
    fn __copy_from(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_ >>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        if (other.with(|__s| __s.size_) == 0_usize) {
            return;
        }
        let __rhs = ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , )
        });
        field!(this.with(|__s| __s.header_.clone()), parent).write(__rhs);
        field!(this.with(|__s| __s.header_.clone()), left).write(
            this.with(|__s| __s.header_.clone())
                .with(|__s| __s.parent.clone()),
        );
        'loop_: while !((this
            .with(|__s| __s.header_.clone())
            .with(|__s| __s.left.clone())
            .with(|__s| __s.left.clone()))
        .is_null())
        {
            field!(this.with(|__s| __s.header_.clone()), left).write(
                this.with(|__s| __s.header_.clone())
                    .with(|__s| __s.left.clone())
                    .with(|__s| __s.left.clone()),
            );
        }
        field!(this.with(|__s| __s.header_.clone()), right).write(
            this.with(|__s| __s.header_.clone())
                .with(|__s| __s.parent.clone()),
        );
        'loop_: while !((this
            .with(|__s| __s.header_.clone())
            .with(|__s| __s.right.clone())
            .with(|__s| __s.right.clone()))
        .is_null())
        {
            field!(this.with(|__s| __s.header_.clone()), right).write(
                this.with(|__s| __s.header_.clone())
                    .with(|__s| __s.right.clone())
                    .with(|__s| __s.right.clone()),
            );
        }
        field!(this, size_).write(other.with(|__s| __s.size_));
    }
    pub fn insert_42_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) {
        let this = this.as_pointer();
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            ({
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__new_75_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , )
            });
            first.prefix_inc();
        }
    }
    fn __new_75_const_int_ref(
        this: LvalueRef<Const<Self>>,
        args: LvalueRef<Const<i32>>,
    ) -> Ptr<std___cpp2rust_tree_node_int_> {
        let this = this.const_cast();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_node_2(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    fn __new_75_int(
        this: LvalueRef<Const<Self>>,
        args: RvalueRef<i32>,
    ) -> Ptr<std___cpp2rust_tree_node_int_> {
        let this = this.const_cast();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_node_3(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    fn __lower_bound_79_int(
        this: LvalueRef<Const<Self>>,
        key: LvalueRef<Const<i32>>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        let this = this.const_cast();
        let key = key.const_cast();
        let mut bound: Ptr<std___cpp2rust_tree_link> = this.with(|__s| __s.header_.clone());
        let mut link: Ptr<std___cpp2rust_tree_link> = this
            .with(|__s| __s.header_.clone())
            .with(|__s| __s.parent.clone());
        'loop_: while !((link).is_null()) {
            if !({
                Rev :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , ((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__key ( (link ).clone() , ) } ) ).const_cast().read()) , (key.read()) , )
            }) {
                bound = (link).clone();
                link = link.with(|__s| __s.left.clone());
            } else {
                link = link.with(|__s| __s.right.clone());
            }
        }
        return bound;
    }
}
impl Destructible
    for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , )
        });
        this.with(|__s| __s.header_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable
    for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_
{
    fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_ >{
        let this = this.as_pointer();
        let other = other.const_cast();
        if (this != (other)) {
            ({
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , )
            });
            field!(this, compare_).write(other.with(|__s| __s.compare_));
            ({
                __cpp2rust_copy_allocator_35(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
            ({
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable
    for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_
{
    fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_ >{
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            ({
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , )
            });
            if ({
                __cpp2rust_takes_memory_26(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    __cpp2rust_move_allocator_30(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                });
                swap(
                    (field_ptr!(this, header_)).bind_lvalue(),
                    (field_ptr!(other, header_)).bind_lvalue(),
                );
                swap(
                    ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                    ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                );
            } else {
                ({
                    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                });
            }
            field!(this, compare_).write(other.with(|__s| __s.compare_));
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_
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
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<i32> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::insert_42_const_int_ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_18 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn begin_19 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn insert_38 ( this: LvalueRef<Self> , value: RvalueRef<i32 >, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let value = value.as_pointer(); { return ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__insert_node ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__new_75_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub fn erase_46 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_int__true_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_tree_link > = ( { __cpp2rust_tree_next_42 ( (position . __link_ ).clone() , ) } ) ;
;
;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__delete ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) } ) , ) } ) ;
return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_47 ( this: LvalueRef<Self> , first : std___cpp2rust_tree_iterator_int__true_ , last : std___cpp2rust_tree_iterator_int__true_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_tree_iterator_int__true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_tree_iterator_int__true_ >  = Rc::new(RefCell::new(last)) ;
if { temporary!(__tmp_22: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_23: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( ( { temporary!(__tmp_22 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::begin_18 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_40 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( __tmp_22.as_pointer() ) , ) } ) ) && ( ( { temporary!(__tmp_23 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_40 ( LvalueRef ::bind ( last .as_pointer() ) , LvalueRef ::bind ( __tmp_23.as_pointer() ) , ) } ) ) } { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
return ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ;
} 'loop_: while ( { operator_ne_1 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) { MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::erase_46 ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , ) } ) ))).as_pointer()).bind_rvalue()).as_pointer() ;
} return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_48 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); object!(range, ((Value<std___cpp2rust_tree_iterator_int__true_>, Value<std___cpp2rust_tree_iterator_int__true_>) ), |range| ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::equal_range_62 ( LvalueRef::bind(this.clone()) , range.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ); ;
;
let mut old_size : usize = this .with(|__s| __s . size_ ) ;
;
;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::erase_47 ( LvalueRef::bind(this.clone()) , { ((*((*range.borrow()) ).0.borrow()) ).clone()  } , { ((*((*range.borrow()) ).1.borrow()) ).clone()  } , ) } ) ;
return ( old_size ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn upper_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__upper_bound_80_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn equal_range_62 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<std___cpp2rust_tree_iterator_int__true_>) > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::upper_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) )))) ) ;
return ;
;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.as_pointer(); ( { __cpp2rust_tree_erase_49 ( this .with(|__s| __s . header_ .clone()) , (link ).clone() , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_24: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_24 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_1 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_24.as_pointer() ) , ) } ) } { 'for_body: { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__new_75_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) , ) } ) ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
link = if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} return parent ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_47 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); { return ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__attach ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) , (node ).clone() , ) } ) ;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); { let key : Ptr< i32 > = (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ;
;
;
let mut next : Ptr< std___cpp2rust_tree_link > = (hint . __link_ ).clone() ;
;
;
if ( ({ (next ).clone() } != { this .with(|__s| __s . header_ .clone())  }) ) && ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__key ( (next ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { next = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
} else if ( ({ (next ).clone() } != { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) ) && ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__key ( ( { __cpp2rust_tree_previous_43 ( (next ).clone() , ) } ) , ) } ) ).const_cast() ) , ) } ) ) { next = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__upper_bound_80_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
} let mut left : bool = if ({ (next ).clone() } == { this .with(|__s| __s . header_ .clone())  }) { ( this .with(|__s| __s . size_ ) == 0_usize ) } else { ( next .with(|__s| __s . left .clone()) ).is_null() } ;
;
;
( { __cpp2rust_tree_insert_47 ( this .with(|__s| __s . header_ .clone()) , if left { (next ).clone() } else { ( { __cpp2rust_tree_previous_43 ( (next ).clone() , ) } ) } , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__new_75_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_42_const_int_ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< i32 > , mut last : Ptr< i32 > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__new_75_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , ) } ) ;
first . prefix_inc () ;
} } fn __new_75_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __upper_bound_80_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_35 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_30 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_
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
impl std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_19 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn insert_38 ( this: LvalueRef<Self> , value: RvalueRef<(Value<i32>, Value<Vec<i8>>) >, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); let value = value.as_pointer(); { return ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__insert_node ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__new_75_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__find_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_25: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_25 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_52 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_25.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_26: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_26 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__new_75_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
link = if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} return parent ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_47 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); { return ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__attach ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) , (node ).clone() , ) } ) ;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); { let key : Ptr< i32 > = (( { std___cpp2rust_key_of_map_int__std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ;
;
;
let mut next : Ptr< std___cpp2rust_tree_link > = (hint . __link_ ).clone() ;
;
;
if ( ({ (next ).clone() } != { this .with(|__s| __s . header_ .clone())  }) ) && ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( (next ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { next = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
} else if ( ({ (next ).clone() } != { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) ) && ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( ( { __cpp2rust_tree_previous_43 ( (next ).clone() , ) } ) , ) } ) ).const_cast() ) , ) } ) ) { next = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__upper_bound_80_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
} let mut left : bool = if ({ (next ).clone() } == { this .with(|__s| __s . header_ .clone())  }) { ( this .with(|__s| __s . size_ ) == 0_usize ) } else { ( next .with(|__s| __s . left .clone()) ).is_null() } ;
;
;
( { __cpp2rust_tree_insert_47 ( this .with(|__s| __s . header_ .clone()) , if left { (next ).clone() } else { ( { __cpp2rust_tree_previous_43 ( (next ).clone() , ) } ) } , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__new_75_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_39_struct_std_pair_int__const_char_ptr__0 ( this: LvalueRef<Self> , value: RvalueRef<(Value<i32>, Value<Ptr< i8 >>) >, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); let value = value.as_pointer(); return ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__insert_node ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__new_75_struct_std_pair_int__const_char_ptr_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ;
} pub fn emplace_44_int_const_char__ref_arr2arr ( this: LvalueRef<Self> , args_0: RvalueRef<i32 >, args_1 : Ptr< i8 > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ { let this = this.as_pointer(); let args_0 = args_0.as_pointer(); return ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__insert_node ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__new_75_int_const_char__ref_arr2arr ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args_0 ).clone() ) , (args_1 ).clone() , ) } ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_int__const_char_ptr_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<Ptr< i8 >>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_int_const_char__ref_arr2arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<i32 >, args_1 : Ptr< i8 > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); return ( { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , (args_1 ).clone() , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char___ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __upper_bound_80_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __find_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_27 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_31 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_multimap_int__std_basic_string_char___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_multimap_int__std_basic_string_char___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_> for std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ {  fn upcast(__p: Ptr< std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____> for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_ > ) -> Ptr< std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____>(offset_of_field!(std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____, __base))) } }
impl std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::constructor_1(field_ptr!(this, __base)) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_int__std_less_int___std_allocator_int__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_> for std_set_int__std_less_int___std_allocator_int__ {  fn upcast(__p: Ptr< std_set_int__std_less_int___std_allocator_int__ > ) -> Ptr< std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_set_int__std_less_int___std_allocator_int__> for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > ) -> Ptr< std_set_int__std_less_int___std_allocator_int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_set_int__std_less_int___std_allocator_int__>(offset_of_field!(std_set_int__std_less_int___std_allocator_int__, __base))) } }
impl std_set_int__std_less_int___std_allocator_int__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<i32>>) {
        let __a0 = __a0.as_pointer();
        {
            temporary!(__tmp_27: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) )
        };
    }
    pub fn constructor_8(
        this: Ptr<Self>,
        __a0: ParameterObject<RandomAccessIterator<i32>>,
        __a1: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let __a0 = __a0.as_pointer();
        let __a1 = __a1.as_pointer();
        {
            temporary!(__tmp_28: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_29: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_4_1(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_28, Constructor::construct((__tmp_28.as_pointer()), (((__a0 ).clone()).bind_rvalue(),)) )) , ParameterObject::bind(temporary!(__tmp_29, Constructor::construct((__tmp_29.as_pointer()), (((__a1 ).clone()).bind_rvalue(),)) )) )
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_> for std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ {  fn upcast(__p: Ptr< std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___> for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ > ) -> Ptr< std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___>(offset_of_field!(std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___, __base))) } }
impl std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_1(field_ptr!(this, __base)) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_P__std_less_P___std_allocator_P__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_ , }
impl Upcast<std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_> for std_set_P__std_less_P___std_allocator_P__ {  fn upcast(__p: Ptr< std_set_P__std_less_P___std_allocator_P__ > ) -> Ptr< std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_set_P__std_less_P___std_allocator_P__>
    for std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_
{
    fn downcast(
        __p: Ptr< std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_ >,
    ) -> Ptr<std_set_P__std_less_P___std_allocator_P__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_set_P__std_less_P___std_allocator_P__>(offset_of_field!(
                std_set_P__std_less_P___std_allocator_P__,
                __base
            ))
        })
    }
}
impl std_set_P__std_less_P___std_allocator_P__ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_set_P__std_less_P___std_allocator_P__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_set_P__std_less_P___std_allocator_P__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_int__Rev__std_allocator_int__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_> for std_set_int__Rev__std_allocator_int__ {  fn upcast(__p: Ptr< std_set_int__Rev__std_allocator_int__ > ) -> Ptr< std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_set_int__Rev__std_allocator_int__>
    for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_
{
    fn downcast(
        __p: Ptr< std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_ >,
    ) -> Ptr<std_set_int__Rev__std_allocator_int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_set_int__Rev__std_allocator_int__>(offset_of_field!(
                std_set_int__Rev__std_allocator_int__,
                __base
            ))
        })
    }
}
impl std_set_int__Rev__std_allocator_int__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_set_int__Rev__std_allocator_int__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_set_int__Rev__std_allocator_int__>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<i32>>) {
        let __a0 = __a0.as_pointer();
        {
            temporary!(__tmp_30: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_30 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) )
        };
    }
}
pub fn operator_eq_53(
    a: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    b: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::size ( LvalueRef::bind(field_ptr!(a , __base) ) , )
        })
    } == {
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::size ( LvalueRef::bind(field_ptr!(b , __base) ) , )
        })
    }) && ({
        __cpp2rust_equal_39(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_ne_54(
    a: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    b: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ operator_eq_53(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn operator_lt_55(
    a: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    b: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ __cpp2rust_less_41(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn swap_56(
    a: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    b: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    ({
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::swap ( LvalueRef::bind(field_ptr!(a , __base) ) , LvalueRef ::bind ( field_ptr!(b , __base) ) , )
    });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_multiset_int__std_less_int___std_allocator_int__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ , }
impl Upcast<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_> for std_multiset_int__std_less_int___std_allocator_int__ {  fn upcast(__p: Ptr< std_multiset_int__std_less_int___std_allocator_int__ > ) -> Ptr< std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_multiset_int__std_less_int___std_allocator_int__> for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_ > ) -> Ptr< std_multiset_int__std_less_int___std_allocator_int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_multiset_int__std_less_int___std_allocator_int__>(offset_of_field!(std_multiset_int__std_less_int___std_allocator_int__, __base))) } }
impl std_multiset_int__std_less_int___std_allocator_int__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_multiset_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_multiset_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<i32>>) {
        let __a0 = __a0.as_pointer();
        {
            temporary!(__tmp_31: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_31 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl P {
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return if ({ this.with(|__s| __s.x) } != { o.with(|__s| __s.x) }) {
            ({ this.with(|__s| __s.x) } < { o.with(|__s| __s.x) })
        } else {
            ({ this.with(|__s| __s.y) } < { o.with(|__s| __s.y) })
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Rev {}
impl Rev {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> bool {
        let this = this.const_cast();
        return (a > b);
    }
}
pub fn pr_57(c: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>) {
    let c = c.const_cast();
    {
        let __begin0: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_19 ( LvalueRef::bind(field_ptr!(c , __base) ) , )
            }),
        ));
        let __end0: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_22 ( LvalueRef::bind(field_ptr!(c , __base) ) , )
            }),
        ));
        'loop_: while ({
            operator_ne_1(
                LvalueRef::bind(__begin0.as_pointer()),
                LvalueRef::bind(__end0.as_pointer()),
            )
        }) {
            'for_body: {
                let x: Ptr<i32> = ({
                    std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                        __begin0.as_pointer(),
                    ))
                })
                .const_cast();
                printf!(b"%d ", (x.read()));
            }
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                __begin0.as_pointer(),
            ));
        }
    }
    printf!(
        b"(%zu)\n",
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::size ( LvalueRef::bind(field_ptr!(c , __base) ) , )
        })
    );
}
pub fn pr_58(c: LvalueRef<Const<std_set_int__Rev__std_allocator_int__>>) {
    let c = c.const_cast();
    {
        let __begin0: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::begin_19 ( LvalueRef::bind(field_ptr!(c , __base) ) , )
            }),
        ));
        let __end0: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::end_22 ( LvalueRef::bind(field_ptr!(c , __base) ) , )
            }),
        ));
        'loop_: while ({
            operator_ne_1(
                LvalueRef::bind(__begin0.as_pointer()),
                LvalueRef::bind(__end0.as_pointer()),
            )
        }) {
            'for_body: {
                let x: Ptr<i32> = ({
                    std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                        __begin0.as_pointer(),
                    ))
                })
                .const_cast();
                printf!(b"%d ", (x.read()));
            }
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                __begin0.as_pointer(),
            ));
        }
    }
    printf!(
        b"(%zu)\n",
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___Rev__std_allocator_int___true_::size ( LvalueRef::bind(field_ptr!(c , __base) ) , )
        })
    );
}
pub fn pr_59(c: LvalueRef<Const<std_multiset_int__std_less_int___std_allocator_int__>>) {
    let c = c.const_cast();
    {
        let __begin0: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::begin_19 ( LvalueRef::bind(field_ptr!(c , __base) ) , )
            }),
        ));
        let __end0: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::end_22 ( LvalueRef::bind(field_ptr!(c , __base) ) , )
            }),
        ));
        'loop_: while ({
            operator_ne_1(
                LvalueRef::bind(__begin0.as_pointer()),
                LvalueRef::bind(__end0.as_pointer()),
            )
        }) {
            'for_body: {
                let x: Ptr<i32> = ({
                    std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                        __begin0.as_pointer(),
                    ))
                })
                .const_cast();
                printf!(b"%d ", (x.read()));
            }
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                __begin0.as_pointer(),
            ));
        }
    }
    printf!(
        b"(%zu)\n",
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::size ( LvalueRef::bind(field_ptr!(c , __base) ) , )
        })
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, (std_set_int__std_less_int___std_allocator_int__), |s| {
        temporary!(__tmp_33: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_32: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_set_int__std_less_int___std_allocator_int__::constructor_11(
            s.clone(),
            ParameterObject::bind(temporary!(
                __tmp_32 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(__tmp_33 = Rc::new(RefCell::new(Box::<[_]>::from([3, 1, 2,]))))
                        .decay()),
                    3
                )))
            )),
        )
    });
    object!(
        r,
        ((Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>)),
        |r| {
            temporary!(__tmp_34: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_34 = Rc::new(RefCell::new(2)));
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_38 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , r.clone() , RvalueRef ::bind ( __tmp_34.as_pointer() ) , )
            })
        }
    );
    printf!(
        b"%d %d\n",
        (({
            std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind({
                (*r.borrow()).0.as_pointer()
            }))
        })
        .const_cast()
        .read()),
        ((*(*r.borrow()).1.borrow()) as i32)
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 200) {
            'for_body: {
                {
                    temporary!(__tmp_35: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __v: Value<(
                            Value<std___cpp2rust_tree_iterator_int__true_>,
                            Value<bool>,
                        )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({
                            temporary!(__tmp_35 = Rc::new(RefCell::new(((i * 37) % 101))));
                            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_38 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_35.as_pointer() ) , )
                        });
                    }
                };
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < 200) {
            'for_body: {
                {
                    temporary!(__tmp_36: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(__tmp_36 = Rc::new(RefCell::new(((i * 31) % 101))));
                        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::erase_48 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_36.as_pointer() ) , )
                    })
                };
            }
            i += 3;
        }
    }
    ({ pr_57(LvalueRef::bind(s.as_pointer())) });
    let it: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new({
        temporary!(__tmp_37: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_37 = Rc::new(RefCell::new(50)));
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::find_54 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_37.as_pointer() ) , )
        })
    }));
    if {
        temporary!(__tmp_38: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_38 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
                    })
                ))
            );
            operator_ne_1(
                LvalueRef::bind(it.as_pointer()),
                LvalueRef::bind(__tmp_38.as_pointer()),
            )
        })
    } {
        printf!(
            b"found %d\n",
            (({
                std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                    it.as_pointer(),
                ))
            })
            .const_cast()
            .read())
        );
    }
    MoveAssignable::move_assign((it .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( (Rc::new(RefCell::new(60 ))).as_pointer() ) , ) } ) ))).as_pointer()).bind_rvalue()).as_pointer() ;
    printf!(
        b"%d ",
        (({
            std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                it.as_pointer(),
            ))
        })
        .const_cast()
        .read())
    );
    std___cpp2rust_tree_iterator_int__true_::operator_dec_8(LvalueRef::bind(it.as_pointer()));
    printf!(
        b"%d ",
        (({
            std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                it.as_pointer(),
            ))
        })
        .const_cast()
        .read())
    );
    MoveAssignable::move_assign((it .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , ) } ) ))).as_pointer()).bind_rvalue()).as_pointer() ;
    std___cpp2rust_tree_iterator_int__true_::operator_dec_8(LvalueRef::bind(it.as_pointer()));
    printf!(
        b"%d\n",
        (({
            std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                it.as_pointer(),
            ))
        })
        .const_cast()
        .read())
    );
    {
        let i: Value<std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__> = Rc::new(
            RefCell::new(
                ({
                    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::rbegin_24 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
                }),
            ),
        );
        'loop_: while {
            temporary!(__tmp_39: Value<std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_39 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::rend_27 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
                        })
                    ))
                );
                operator_ne_0(
                    LvalueRef::bind(i.as_pointer()),
                    LvalueRef::bind(__tmp_39.as_pointer()),
                )
            })
        } {
            'for_body: {
                printf!( b"%d " , ((( { std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ :: operator_deref ( LvalueRef::bind(i .as_pointer() ) , ) } ) ).const_cast().read()) );
            }
            std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__::operator_inc_8(
                LvalueRef::bind(i.as_pointer()),
            );
        }
    }
    printf!(b"\n");
    object!(
        t,
        std_set_int__std_less_int___std_allocator_int__::constructor_3(LvalueRef::bind(
            s.as_pointer()
        ))
    );
    ({
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::erase_46 ( LvalueRef::bind(field_ptr!(t .as_pointer() , __base) ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(field_ptr!(t .as_pointer() , __base) ) , ) } ) , )
    });
    printf!(
        b"%d %d %d\n",
        (({
            operator_eq_53(
                LvalueRef::bind(t.as_pointer()),
                LvalueRef::bind(s.as_pointer()),
            )
        }) as i32),
        (({
            operator_lt_55(
                LvalueRef::bind(s.as_pointer()),
                LvalueRef::bind(t.as_pointer()),
            )
        }) as i32),
        (({
            operator_ne_54(
                LvalueRef::bind(t.as_pointer()),
                LvalueRef::bind(s.as_pointer()),
            )
        }) as i32)
    );
    assign!(t = RvalueRef(s));
    printf!(
        b"%zu %zu\n",
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::size ( LvalueRef::bind(field_ptr!(t .as_pointer() , __base) ) , )
        }),
        ({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::size ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
        })
    );
    {
        temporary!(__tmp_41: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_40: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_40 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(__tmp_41 = Rc::new(RefCell::new(Box::<[_]>::from([5, 6,]))))
                        .decay()),
                    2
                )))
            );
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ :: operator_assign_17 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , ParameterObject::bind(__tmp_40.as_pointer()) , )
        })
    };
    ({
        swap_56(
            LvalueRef::bind(s.as_pointer()),
            LvalueRef::bind(t.as_pointer()),
        )
    });
    ({ pr_57(LvalueRef::bind(t.as_pointer())) });
    object!(n, std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_1());
    {
        temporary!(__tmp_42: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_42 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::insert_38 ( LvalueRef::bind(field_ptr!(n .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_42.as_pointer() ) , )
            });
        }
    };
    {
        let __v: Value<(
            Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_>,
            Value<bool>,
        )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({
            std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::emplace_44_const_char__ref_arr2arr ( LvalueRef::bind(field_ptr!(n .as_pointer() , __base) ) , __v.as_pointer() , Ptr::<i8 >::from_string_literal(b"a" ) , )
        });
    };
    {
        temporary!(__tmp_43: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_43 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::insert_38 ( LvalueRef::bind(field_ptr!(n .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_43.as_pointer() ) , )
            });
        }
    };
    {
        let __begin1: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_> = Rc::new(
            RefCell::new(
                ({
                    std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::begin_18 ( LvalueRef::bind(field_ptr!(n .as_pointer() , __base) ) , )
                }),
            ),
        );
        let __end1: Value<std___cpp2rust_tree_iterator_std_basic_string_char___true_> = Rc::new(
            RefCell::new(
                ({
                    std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(field_ptr!(n .as_pointer() , __base) ) , )
                }),
            ),
        );
        'loop_: while ({
            operator_ne_50(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let x: Ptr<Vec<i8>> = ({
                    std___cpp2rust_tree_iterator_std_basic_string_char___true_::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .const_cast();
                printf!(b"%s ", (x.decay()));
            }
            std___cpp2rust_tree_iterator_std_basic_string_char___true_::operator_inc_6(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    {
        temporary!(__tmp_44: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%zu\n",
            ({
                temporary!(
                    __tmp_44 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::count ( LvalueRef::bind(field_ptr!(n .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_44.as_pointer() ) , )
            })
        )
    };
    object!(
        ps,
        std_set_P__std_less_P___std_allocator_P__::constructor_1()
    );
    {
        temporary!(__tmp_45: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_tree_iterator_P__true_>, Value<bool>)> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_45 = Rc::new(RefCell::new(P { x: 2, y: 1 })));
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::insert_38 ( LvalueRef::bind(field_ptr!(ps .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_45.as_pointer() ) , )
            });
        }
    };
    {
        temporary!(__tmp_46: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_tree_iterator_P__true_>, Value<bool>)> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_46 = Rc::new(RefCell::new(P { x: 1, y: 5 })));
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::insert_38 ( LvalueRef::bind(field_ptr!(ps .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_46.as_pointer() ) , )
            });
        }
    };
    {
        temporary!(__tmp_47: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_tree_iterator_P__true_>, Value<bool>)> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_47 = Rc::new(RefCell::new(P { x: 1, y: 2 })));
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::insert_38 ( LvalueRef::bind(field_ptr!(ps .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_47.as_pointer() ) , )
            });
        }
    };
    {
        let __begin1: Value<std___cpp2rust_tree_iterator_P__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::begin_18 ( LvalueRef::bind(field_ptr!(ps .as_pointer() , __base) ) , )
            }),
        ));
        let __end1: Value<std___cpp2rust_tree_iterator_P__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_P__P__std___cpp2rust_key_of_set_P___std_less_P___std_allocator_P___true_::end_21 ( LvalueRef::bind(field_ptr!(ps .as_pointer() , __base) ) , )
            }),
        ));
        'loop_: while ({
            operator_ne_51(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let p: Ptr<P> = ({
                    std___cpp2rust_tree_iterator_P__true_::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .const_cast();
                printf!(b"(%d,%d)", p.with(|__s| __s.x), p.with(|__s| __s.y));
            }
            std___cpp2rust_tree_iterator_P__true_::operator_inc_6(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    printf!(b"\n");
    object!(d, (std_set_int__Rev__std_allocator_int__), |d| {
        temporary!(__tmp_49: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_48: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_set_int__Rev__std_allocator_int__::constructor_11(
            d.clone(),
            ParameterObject::bind(temporary!(
                __tmp_48 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(__tmp_49 = Rc::new(RefCell::new(Box::<[_]>::from([1, 5, 3,]))))
                        .decay()),
                    3
                )))
            )),
        )
    });
    ({ pr_58(LvalueRef::bind(d.as_pointer())) });
    object!(
        m,
        (std_multiset_int__std_less_int___std_allocator_int__),
        |m| {
            temporary!(__tmp_51: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_50: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_multiset_int__std_less_int___std_allocator_int__::constructor_11(
                m.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_50 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_51 = Rc::new(RefCell::new(Box::<[_]>::from([4, 1, 4, 2,])))
                        )
                        .decay()),
                        4
                    )))
                )),
            )
        }
    );
    {
        temporary!(__tmp_52: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_52 = Rc::new(RefCell::new(4)));
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::insert_38 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , RvalueRef ::bind ( __tmp_52.as_pointer() ) , )
        })
    };
    ({ pr_59(LvalueRef::bind(m.as_pointer())) });
    object!(
        e,
        (
            (
                Value<std___cpp2rust_tree_iterator_int__true_>,
                Value<std___cpp2rust_tree_iterator_int__true_>
            )
        ),
        |e| {
            temporary!(__tmp_53: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_53 = Rc::new(RefCell::new(4)));
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::equal_range_62 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , e.clone() , LvalueRef ::bind ( __tmp_53.as_pointer() ) , )
            })
        }
    );
    let mut c: i32 = 0;
    {
        let i: Value<std___cpp2rust_tree_iterator_int__true_> =
            Rc::new(RefCell::new((*(*e.borrow()).0.borrow()).clone()));
        'loop_: while ({
            operator_ne_1(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind({ (*e.borrow()).1.as_pointer() }),
            )
        }) {
            'for_body: {
                c.postfix_inc();
            }
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                i.as_pointer(),
            ));
        }
    }
    {
        temporary!(__tmp_54: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %zu\n",
            c,
            ({
                temporary!(__tmp_54 = Rc::new(RefCell::new(4)));
                std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___false_::erase_48 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_54.as_pointer() ) , )
            })
        )
    };
    ({ pr_59(LvalueRef::bind(m.as_pointer())) });
    object!(mm, std_multimap_int__std_basic_string_char___std_less_int___std_allocator_std_pair_const_int__std_basic_string_char____::constructor_1());
    {
        temporary!(__tmp_55: Value<(Value<i32>, Value<Vec<i8>>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_55 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new((1))),
                    Rc::new(RefCell::new(
                        ({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        })
                    ))
                )))
            );
            std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::insert_38 ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , RvalueRef ::bind ( __tmp_55.as_pointer() ) , )
        })
    };
    {
        temporary!(__tmp_57: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<(Value<i32>, Value<Ptr< i8 >>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_56,
                ({
                    temporary!(__tmp_57 = Rc::new(RefCell::new(0)));
                    make_pair_60(
                        __tmp_56.as_pointer(),
                        RvalueRef::bind(__tmp_57.as_pointer()),
                        Ptr::<i8>::from_string_literal(b"y"),
                    )
                })
            );
            std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::insert_39_struct_std_pair_int__const_char_ptr__0 ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , RvalueRef ::bind ( __tmp_56.as_pointer() ) , )
        })
    };
    {
        temporary!(__tmp_58: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_58 = Rc::new(RefCell::new(1)));
            std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::emplace_44_int_const_char__ref_arr2arr ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , RvalueRef ::bind ( __tmp_58.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"z" ) , )
        })
    };
    {
        let __begin1: Value<
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
        > = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::begin_18 ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , )
            }),
        ));
        let __end1: Value<
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_,
        > = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::end_21 ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , )
            }),
        ));
        'loop_: while ({
            operator_ne_52(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let __decomp_61 : Ptr< (Value<i32>, Value<Vec<i8>>) > = (( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).as_pointer() ;
                let k: Ptr<i32> = ({
                    (*__decomp_61.upgrade().deref())
                        .get_value::<0>()
                        .as_pointer()
                });
                let v: Ptr<Vec<i8>> = ({
                    (*__decomp_61.upgrade().deref())
                        .get_value::<1>()
                        .as_pointer()
                });
                printf!(b"%d=%s ", (k.read()), (v.decay()));
            }
            std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    printf!(b"\n");
    {
        temporary!(__tmp_60: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match ((( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_60 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::begin_18 ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() ,) { (__tmp_59,) => { __tmp_59.with_mut(|__b0| {let mut __s = (Ptr::<i8 >::from_string_literal(b"w" ) ).to_c_bytes(); __s.push(0); ((*__b0)) = __s;}) } }
    };
    {
        temporary!(__tmp_62: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_61: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%s\n" , ((( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_61 = Rc::new(RefCell::new(( { temporary!(__tmp_62 = Rc::new(RefCell::new(0 ))); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char____std___cpp2rust_key_of_map_int__std_basic_string_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char_____false_::find_54 ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_62.as_pointer() ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).1 .decay() ) )
    };
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([9, 8, 9,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(
        fv,
        (std_set_int__std_less_int___std_allocator_int__),
        |fv| {
            temporary!(__tmp_63: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_64: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_set_int__std_less_int___std_allocator_int__::constructor_8(
                fv.clone(),
                ParameterObject::bind(temporary!(__tmp_63 = Rc::new(RefCell::new((v).begin())))),
                ParameterObject::bind(temporary!(__tmp_64 = Rc::new(RefCell::new((v).end())))),
            )
        }
    );
    ({ pr_57(LvalueRef::bind(fv.as_pointer())) });
    object!(mut back, (CxxVector<i32>), |back| {
        CxxVector::construct_range((back), ((Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(field_ptr!(fv .as_pointer() , __base) ) , ) } ) ))).as_pointer()).bind_parameter_object(), ((Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(field_ptr!(fv .as_pointer() , __base) ) , ) } ) ))).as_pointer()).bind_parameter_object(), ())
    });
    printf!(b"%zu\n", (back).size());
    return 0;
}
pub fn make_pair_60(__return: Ptr<(Value<i32>, Value<Ptr<i8>>)>, x: RvalueRef<i32>, y: Ptr<i8>) {
    let x = x.as_pointer();
    {
        {
            let mut second: Ptr<i8> = (y).clone();
            __return.write((
                Rc::new(RefCell::new((x.read()))),
                Rc::new(RefCell::new(((second).clone()))),
            ));
            return;
        }
    }
    panic!("ub: non-void function does not return a value")
}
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
impl Swappable for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type IndirectionResult = LvalueRef<Const<Vec<i8>>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_P__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_P__true_ {
    type IndirectionResult = LvalueRef<Const<P>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<P>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_P__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_P__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<Vec<i8>>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<Vec<i8>>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_less_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_P__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_P__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char____false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_int__true_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ operator_eq_40(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_int__true_
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write(({ operator_ne_1(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
pub fn __cpp2rust_init_globals() {}
